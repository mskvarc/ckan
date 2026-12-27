"""The test sites: where they are, how to call them, and the compose services of each release.

Run as a program, it writes the releases' compose file to the given path: python3 sites.py target/sites/releases.json
"""

import json
import os
import pathlib
import subprocess
import sys
import time
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
STATE = ROOT / "target" / "sites"
ADMIN = "site-admin"
PASSWORD = "throwaway-password"
# The releases to run: all of them, unless this variable names some.
CHOICE = "CKAN_LIVE_RELEASES"


def chosen(releases, names):
    """The releases listed in `names`, a text such as `2.11,2.12`."""
    unknown = set(names.split(",")) - {release["name"] for release in releases}
    if unknown:
        raise SystemExit(f"{CHOICE}: no release of tests/releases.toml has the name {', '.join(sorted(unknown))!r}")
    return [release for release in releases if release["name"] in names.split(",")]


RELEASES = tomllib.loads((ROOT / "tests" / "releases.toml").read_text())["release"]
if os.environ.get(CHOICE):
    RELEASES = chosen(RELEASES, os.environ[CHOICE])


# Answers one call the way the site would with other settings. It runs in the site's container and uses the site's own
# settings, except for the ones the call brings.
WITH_SETTINGS = """
import json, os, sys
from ckan.cli import CKANConfigLoader
from ckan.config.middleware import make_app
call = json.load(sys.stdin)
config = CKANConfigLoader(os.environ["CKAN_INI"]).get_config()
# 2.10 loads the plugins before it looks at the environment, and every release looks at it afterwards.
os.environ["CKAN__PLUGINS"] = call["settings"].get("ckan.plugins", os.environ["CKAN__PLUGINS"])
config.update(call["settings"])
app = make_app(config)
answer = getattr(app, "_wsgi_app", app).test_client().post(call["path"], json=call["arguments"], headers={"Authorization": call["token"]})
print("ANSWER", json.dumps([answer.status_code, answer.headers["Content-Type"], answer.get_data(as_text=True)]))
"""


class Answer:
    """What a site answered: the status, the content type and the body, parsed if it's JSON."""

    def __init__(self, status, content_type, raw):
        self.status = status
        self.content_type = content_type
        self.raw = raw
        try:
            self.body = json.loads(raw)
            self.is_json = True
        except ValueError:
            self.body = raw.decode("utf-8", "replace")
            self.is_json = False

    @property
    def succeeded(self):
        return self.status == 200 and isinstance(self.body, dict) and self.body.get("success") is True

    @property
    def result(self):
        return self.body["result"]

    def __str__(self):
        shown = self.body.get("error", self.body) if isinstance(self.body, dict) else self.body
        return f"{self.status} {json.dumps(shown)[:400]}"


class Upload:
    """A file sent as one field of a multipart form."""

    def __init__(self, filename, content, media_type):
        self.filename = filename
        self.content = content
        self.media_type = media_type


class Site:
    """One test site. Calls go through curl, so nothing here reads a request the way the crate writes it."""

    def __init__(self, release):
        self.release = release
        self.name = release["name"]
        self.slug = self.name.replace(".", "-")
        self.base = f"http://localhost:{release['port']}"

    def post(self, path, body, token=None, content_type="application/json"):
        """Sends a body as it is."""
        return self.send(path, ["-H", f"Content-Type: {content_type}", "--data-binary", "@-"], token, body)

    def call(self, action, arguments=None, token=None, form=None):
        """Calls an action with a JSON body, or with the fields of `form` as multipart."""
        path = f"/api/3/action/{action}"
        if form is None:
            return self.post(path, json.dumps(arguments or {}).encode(), token)
        STATE.mkdir(parents=True, exist_ok=True)
        options = []
        for name, value in form.items():
            if isinstance(value, Upload):
                file = STATE / f"upload-{self.slug}"
                file.write_bytes(value.content)
                options += ["-F", f"{name}=@{file};filename={value.filename};type={value.media_type}"]
            else:
                options += ["--form-string", f"{name}={value}"]
        return self.send(path, options, token, b"")

    def call_with(self, settings, action, arguments, token):
        """Calls an action with settings that the site itself doesn't have."""
        call = {"path": f"/api/3/action/{action}", "arguments": arguments or {}, "token": token, "settings": settings}
        command = ["docker", "exec", "--interactive", self.container("site"), "python3", "-c", WITH_SETTINGS]
        done = subprocess.run(command, input=json.dumps(call), capture_output=True, text=True, check=True)
        answer = next(line for line in done.stdout.splitlines() if line.startswith("ANSWER "))
        status, content_type, body = json.loads(answer.removeprefix("ANSWER "))
        return Answer(status, content_type, body.encode())

    def send(self, path, options, token, body):
        command = ["curl", "-sS", "-m", "120", "-w", "\\n%{http_code} %{content_type}", *options]
        if token is not None:
            command += ["-H", f"Authorization: {token}"]
        done = subprocess.run([*command, self.base + path], input=body, capture_output=True, check=False)
        if done.returncode:
            raise SystemExit(f"{self.name} {path}: curl {done.returncode}: {done.stderr.decode()}")
        raw, _, trailer = done.stdout.rpartition(b"\n")
        status, _, content_type = trailer.decode().partition(" ")
        return Answer(int(status), content_type, raw)

    def must(self, action, arguments=None, token=None, form=None):
        """Calls an action that has to succeed and returns its result."""
        answer = self.call(action, arguments, token, form)
        if not answer.succeeded:
            raise SystemExit(f"{self.name} {action} {json.dumps(arguments)}: {answer}")
        return answer.result

    def container(self, service):
        return f"ckan-client-sites-{service}-{self.slug}-1"

    def ckan(self, *arguments):
        """Runs the `ckan` command inside the site's container and returns what it printed."""
        command = ["docker", "exec", self.container("site"), "ckan", *arguments]
        return subprocess.run(command, capture_output=True, text=True, check=True).stdout

    def sql(self, statement):
        """Changes the site's database behind CKAN's back."""
        options = ["--username", "ckan", "--dbname", "ckan", "--set", "ON_ERROR_STOP=1", "--command", statement]
        subprocess.run(["docker", "exec", self.container("database"), "psql", *options], capture_output=True, check=True)

    def untracked_file(self, location, text):
        """Puts a file into the default storage of a 2.12 site behind CKAN's back."""
        self.write_file(f"{self.release['environment']['CKAN__FILES__STORAGE__DEFAULT__PATH']}/{location}", text)

    def write_file(self, path, text):
        """Writes a file inside the site's container."""
        command = ["docker", "exec", "--interactive", self.container("site"), "sh", "-c", f'cat > "{path}"']
        subprocess.run(command, input=text.encode(), check=True)

    def stop_search(self):
        subprocess.run(["docker", "stop", self.container("solr")], capture_output=True, check=True)

    def start_search(self):
        """Starts the search server again and waits until the site can search."""
        subprocess.run(["docker", "start", self.container("solr")], capture_output=True, check=True)
        for _ in range(120):
            if self.call("package_search", {"rows": 0}).succeeded:
                return
            time.sleep(1)
        raise SystemExit(f"{self.name}: the search server did not come back")

    def tokens(self):
        """The tokens the seed wrote, by user name."""
        return json.loads((STATE / f"{self.name}.json").read_text())["tokens"]


def services():
    """The compose services of every release."""
    templates = str(ROOT / "tests" / "live" / "release.yaml")

    def based_on(service, **settings):
        return {"extends": {"file": templates, "service": service}, **settings}

    result = {}
    for index, release in enumerate(RELEASES):
        slug = Site(release).slug
        database, solr, site = f"database-{slug}", f"solr-{slug}", f"site-{slug}"
        result[database] = based_on("database")
        result[solr] = based_on("solr", image=release["solr-image"])
        result[site] = based_on(
            "site",
            image=release["image"],
            depends_on={database: {"condition": "service_healthy"}, solr: {"condition": "service_started"}, "redis": {"condition": "service_started"}},
            ports=[f"127.0.0.1:{release['port']}:5000"],
            environment={
                "CKAN__PLUGINS": " ".join(release["plugins"]),
                "CKAN_SITE_URL": Site(release).base,
                "CKAN_SITE_ID": site,
                "CKAN_REDIS_URL": f"redis://redis:6379/{index}",
                "CKAN__DATAPUSHER__CALLBACK_URL_BASE": f"http://{site}:5000",
                "CKAN_SQLALCHEMY_URL": f"postgresql://ckan:ckan@{database}/ckan",
                "CKAN_DATASTORE_WRITE_URL": f"postgresql://ckan:ckan@{database}/datastore",
                "CKAN_DATASTORE_READ_URL": f"postgresql://datastore_ro:datastore@{database}/datastore",
                "CKAN_SOLR_URL": f"http://{solr}:8983/solr/ckan",
                **release.get("environment", {}),
            },
        )
    return {"services": result}


if __name__ == "__main__":
    target = pathlib.Path(sys.argv[1])
    target.parent.mkdir(parents=True, exist_ok=True)
    # JSON is YAML too, so compose can read it.
    target.write_text(json.dumps(services(), indent=2) + "\n")
