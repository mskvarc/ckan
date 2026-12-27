"""Records what each test site answers to every action, as tests/fixtures/<release>/<action>[.<case>].json.

    python3 record.py                                every action on every release
    python3 record.py --release 2.12                 one release
    python3 record.py datastore_search 'file_*'      runs everything, writes only the matching fixtures

The sites have to be up and seeded: bash tests/live/sites.sh up. You can record on the same sites again, but the last
scenario deletes every activity and stops the search server for a moment. If a test relies on those, start fresh sites
afterwards.

It exits with 0 only when every call was answered as its scenario expects, every action of the release has a recorded
success, and no fixture holds a secret.
"""

import argparse
import concurrent.futures
import fnmatch
import tomllib

from recorder import SURFACE, Recorder
from scenarios import (
    activities,
    administration,
    collaborators,
    datapusher,
    datasets,
    datastore,
    errors,
    files,
    follows,
    missing_values,
    organizations,
    resources,
    tags,
    users,
)
from sites import RELEASES

# `errors` comes last because it stops the search server. `activities` comes late because it deletes all activities.
SCENARIOS = [datasets, resources, organizations, users, collaborators, follows, tags, administration, files, datastore, datapusher, activities, missing_values, errors]


def record(release, wanted):
    recorder = Recorder(release)
    for scenario in SCENARIOS:
        scenario.run(recorder)
    excluded = tomllib.loads((SURFACE / "excluded.toml").read_text())["actions"]
    problems = recorder.problems
    problems += [f"{recorder.release} {action}: no recorded success" for action in recorder.unrecorded(excluded)]
    leaks = [f"{recorder.release} {name}: holds a secret" for name in recorder.leaks()]
    if leaks:
        return 0, problems + leaks
    return recorder.write(wanted), problems


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--release", action="append")
    parser.add_argument("patterns", nargs="*")
    options = parser.parse_args()
    releases = [release for release in RELEASES if not options.release or release["name"] in options.release]

    def wanted(name):
        return not options.patterns or any(fnmatch.fnmatch(name, pattern) or name.split(".")[0] == pattern for pattern in options.patterns)

    failed = False
    with concurrent.futures.ThreadPoolExecutor(len(releases)) as pool:
        for release, (written, problems) in zip(releases, pool.map(lambda release: record(release, wanted), releases)):
            print(f"{release['name']}: {written} fixtures written, {len(problems)} problems")
            for problem in problems:
                print(f"  {problem}")
            failed |= bool(problems)
    raise SystemExit(1 if failed else 0)


if __name__ == "__main__":
    main()
