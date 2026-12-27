"""Seeds the test sites with the records that the recorder and the live tests read.

    python3 seed.py

It looks up every record before creating it, so a second run changes nothing. Whatever you need to find the records
again goes to target/sites/<release>.json: the address, a token for each user, and the ids of the resources.
"""

import concurrent.futures
import json

from sites import ADMIN, PASSWORD, RELEASES, STATE, Site, Upload

USERS = {
    "org-admin": "Olga Admin",
    "org-editor": "Edgar Editor",
    "org-member": "Mona Member",
    "collaborator": "Cole Collaborator",
    "outsider": "Otto Outsider",
}
TABLE = {
    "fields": [
        {"id": "station", "type": "text", "info": {"label": "Station", "notes": "Name of the station", "type_override": "text"}},
        {"id": "reading", "type": "numeric"},
        {"id": "count", "type": "int"},
        {"id": "measured", "type": "timestamp"},
        {"id": "details", "type": "json"},
        {"id": "labels", "type": "_text"},
    ],
    "records": [
        {"station": "North", "reading": 1.5, "count": 1, "measured": "2025-01-01T00:00:00", "details": {"ok": True}, "labels": ["a", "b"]},
        {"station": "South", "reading": 2.25, "count": 2, "measured": "2025-01-02T00:00:00", "details": None, "labels": []},
        {"station": "East", "reading": None, "count": 3, "measured": None, "details": {"ok": False}, "labels": None},
        {"station": "West", "reading": 4, "count": 4, "measured": "2025-01-04T12:30:00", "details": {"note": "calm"}, "labels": ["c"]},
    ],
    "primary_key": ["station"],
    "indexes": ["count"],
    "aliases": ["seeded_readings"],
}


def ensure(site, token, show, name, create, arguments):
    """The record with that name, created if it's missing."""
    answer = site.call(show, {"id": name}, token)
    if answer.succeeded:
        return answer.result
    if answer.status != 404:
        raise SystemExit(f"{site.name} {show} {name}: {answer}")
    return site.must(create, arguments, token)


def tokens(site):
    """A working token for each user, reusing the ones from an earlier run if they still work."""
    file = STATE / f"{site.name}.json"
    known = json.loads(file.read_text())["tokens"] if file.exists() else {}
    # With a token that doesn't work you're an anonymous caller, who has no user to show.
    working = {name: token for name, token in known.items() if site.call("user_show", {}, token).succeeded}
    if ADMIN not in working:
        working[ADMIN] = site.ckan("user", "token", "add", ADMIN, "seed").split()[-1]
    for name, fullname in USERS.items():
        account = {"name": name, "fullname": fullname, "email": f"{name}@example.org", "password": PASSWORD, "about": f"{fullname} is invented."}
        ensure(site, working[ADMIN], "user_show", name, "user_create", account)
        if name not in working:
            working[name] = site.must("api_token_create", {"user": name, "name": "seed"}, working[ADMIN])["token"]
    return working


def organizations_and_groups(site, admin):
    for kind, noun in (("organization", "organisation"), ("group", "group")):
        ensure(site, admin, f"{kind}_show", f"seeded-parent-{kind}", f"{kind}_create", {"name": f"seeded-parent-{kind}", "title": f"Seeded parent {noun}"})
        record = {
            "name": f"seeded-{kind}",
            "title": f"Seeded {noun}",
            "description": f"An invented {noun} for tests.",
            "image_url": "https://example.org/logo.png",
            "extras": [{"key": "region", "value": "north"}],
            "groups": [{"name": f"seeded-parent-{kind}"}],
        }
        ensure(site, admin, f"{kind}_show", f"seeded-{kind}", f"{kind}_create", record)
    for user, role in (("org-admin", "admin"), ("org-editor", "editor"), ("org-member", "member")):
        site.must("organization_member_create", {"id": "seeded-organization", "username": user, "role": role}, admin)
    site.must("group_member_create", {"id": "seeded-group", "username": "org-member", "role": "member"}, admin)
    vocabulary = {"name": "seeded-vocabulary", "tags": [{"name": "alpha"}, {"name": "beta"}]}
    ensure(site, admin, "vocabulary_show", "seeded-vocabulary", "vocabulary_create", vocabulary)


def datasets(site, admin):
    """Creates the datasets and returns the resource ids of the first one, by name."""
    dataset = {
        "name": "seeded-dataset",
        "title": "Seeded dataset",
        "notes": "An invented dataset for tests.\n\nIt has a link, a file and a table.",
        "url": "https://example.org/seeded",
        "version": "1.0",
        "author": "Ada Author",
        "author_email": "ada.author@example.org",
        "maintainer": "Mika Maintainer",
        "maintainer_email": "mika.maintainer@example.org",
        "license_id": "cc-by",
        "owner_org": "seeded-organization",
        "tags": [{"name": "seeded"}, {"name": "water quality"}],
        "groups": [{"name": "seeded-group"}],
        "extras": [{"key": "frequency", "value": "yearly"}, {"key": "contact", "value": "example.org"}],
    }
    found = ensure(site, admin, "package_show", "seeded-dataset", "package_create", dataset)
    ensure(site, admin, "package_show", "seeded-related-dataset", "package_create", {"name": "seeded-related-dataset", "owner_org": "seeded-organization"})
    private = {"name": "seeded-private-dataset", "private": True, "owner_org": "seeded-organization"}
    ensure(site, admin, "package_show", "seeded-private-dataset", "package_create", private)

    resources = {resource["name"]: resource["id"] for resource in found["resources"]}
    if "link" not in resources:
        link = {"package_id": found["id"], "name": "link", "url": "https://example.org/data.csv", "format": "csv", "description": "A file kept elsewhere."}
        resources["link"] = site.must("resource_create", link, admin)["id"]
    if "file" not in resources:
        form = {"package_id": found["id"], "name": "file", "upload": Upload("readings.csv", b"station,reading\nNorth,1.5\nSouth,2.25\n", "text/csv")}
        resources["file"] = site.must("resource_create", token=admin, form=form)["id"]
    if "table" not in resources:
        table = {"resource": {"package_id": found["id"], "name": "table"}, **TABLE}
        resources["table"] = site.must("datastore_create", table, admin)["resource_id"]
    if not site.must("resource_view_list", {"id": resources["file"]}, admin):
        view = {"resource_id": resources["file"], "title": "Seeded view", "description": "The file as text.", "view_type": "text_view"}
        site.must("resource_view_create", view, admin)

    site.must("package_collaborator_create", {"id": "seeded-dataset", "user_id": "collaborator", "capacity": "editor"}, admin)
    related = {"subject": "seeded-dataset", "object": "seeded-related-dataset", "type": "depends_on"}
    # CKAN has no action that shows a single relationship, and answers 404 when a dataset has none of the type you ask
    # for.
    if not site.call("package_relationships_list", {"id": "seeded-dataset", "rel": "depends_on"}, admin).succeeded:
        site.must("package_relationship_create", {**related, "comment": "Seeded"}, admin)
    return resources


def follows(site, all_tokens):
    outsider = all_tokens["outsider"]
    for kind, name in (("dataset", "seeded-dataset"), ("group", "seeded-group"), ("group", "seeded-organization"), ("user", "org-editor")):
        if not site.must(f"am_following_{kind}", {"id": name}, outsider):
            site.must(f"follow_{kind}", {"id": name}, outsider)


def seed(release):
    site = Site(release)
    all_tokens = tokens(site)
    organizations_and_groups(site, all_tokens[ADMIN])
    resources = datasets(site, all_tokens[ADMIN])
    follows(site, all_tokens)
    STATE.mkdir(parents=True, exist_ok=True)
    state = {"release": site.name, "url": site.base, "tokens": all_tokens, "resources": resources}
    (STATE / f"{site.name}.json").write_text(json.dumps(state, indent=2) + "\n")
    return f"{site.name}: seeded"


if __name__ == "__main__":
    with concurrent.futures.ThreadPoolExecutor(len(RELEASES)) as pool:
        for line in pool.map(seed, RELEASES):
            print(line)
