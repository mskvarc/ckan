"""Calls actions on one test site and keeps each exchange as a fixture."""

import json
import re
import shutil

from sites import ADMIN, ROOT, Site, Upload

FIXTURES = ROOT / "tests" / "fixtures"
SURFACE = ROOT / "tests" / "surface"
REDACTED = "[redacted]"
# Members whose value is a secret, wherever they appear.
SECRET_MEMBERS = {"apikey", "api_key", "api_token", "job_key", "password_hash", "reset_key", "token"}
# What a CKAN token (a JSON Web Token), a form's signed token and a stored password hash look like.
SECRET_TEXT = re.compile(r"eyJ[\w-]+\.[\w-]+\.[\w-]+|\bI[\w-]{40,}\.[\w-]{6}\.[\w-]{27}\b|\$pbkdf2[^\"\s]*")


def redact(value):
    """The same JSON value with every secret replaced by a placeholder."""
    if isinstance(value, dict):
        return {key: REDACTED if key in SECRET_MEMBERS and isinstance(member, str) and member else redact(member) for key, member in value.items()}
    if isinstance(value, list):
        return [redact(item) for item in value]
    return SECRET_TEXT.sub(REDACTED, value) if isinstance(value, str) else value


class Recorder:
    """Scenarios call `record` and get back the result, or the error if they expect one."""

    def __init__(self, release):
        self.site = Site(release)
        self.release = release["name"]
        self.tokens = self.site.tokens()
        self.resources = json.loads((self.state_file()).read_text())["resources"]
        self.actions = json.loads((SURFACE / f"{self.release}.json").read_text())["actions"]
        self.suffix = self.unused_suffix()
        self.exchanges = {}
        self.problems = []

    def state_file(self):
        return ROOT / "target" / "sites" / f"{self.release}.json"

    def unused_suffix(self):
        """Empty on a site that was never recorded, otherwise a number, because CKAN keeps the names of deleted users."""
        run = 1
        while self.site.call("user_show", {"id": f"recorded-user{f'-{run}' if run > 1 else ''}"}, self.tokens[ADMIN]).succeeded:
            run += 1
        return f"-{run}" if run > 1 else ""

    def name(self, label):
        """A name that no earlier recording on this site used."""
        return f"recorded-{label}{self.suffix}"

    def has(self, action):
        return action in self.actions

    def before(self, release):
        """Whether the site is older than the given release."""
        return parts(self.release) < parts(release)

    def must(self, action, arguments=None, user=ADMIN, form=None):
        """Prepares something without recording it."""
        return self.site.must(action, arguments, self.tokens.get(user), form)

    def record(self, action, arguments=None, *, case=None, user=ADMIN, form=None, error=None, settings=None):
        """Records one call. If `settings` has any, the site is called with those settings.

        `error` is the kind of error we expect. Where releases differ, it's the kind for each release, and the rest have to
        succeed. If the release doesn't have the action, the call is skipped, unless that's what we want to record.
        """
        if isinstance(error, dict):
            error = error.get(self.release)
        if not self.has(action) and error is None:
            return None
        token = self.tokens[user] if user else None
        answer = self.site.call(action, arguments, token, form) if settings is None else self.site.call_with(settings, action, arguments, token)
        name = f"{action}.{case}" if case else action
        request = {"path": f"/api/3/action/{action}"}
        if form is None:
            request["body"] = arguments or {}
        else:
            request["form"] = {field: described(value) for field, value in form.items()}
        self.keep(name, action, case, user, request, answer)
        kind = kind_of(answer)
        if kind != error:
            self.problems.append(f"{self.release} {name}: expected {error or 'success'}, got {answer}")
            return {}
        return answer.result if error is None else answer.body

    def record_raw(self, case, path, body, *, user=ADMIN, content_type="application/json", kind=None):
        """Records a request that isn't a well-formed call of an action."""
        answer = self.site.post(path, body, self.tokens[user] if user else None, content_type)
        request = {"path": path, "content_type": content_type, "text": body.decode()}
        self.keep(f"request.{case}", None, case, user, request, answer)
        if kind_of(answer) != kind:
            self.problems.append(f"{self.release} {case}: expected {kind}, got {answer}")

    def keep(self, name, action, case, user, request, answer):
        if name in self.exchanges:
            raise SystemExit(f"{name} is recorded twice")
        response = {"status": answer.status, "content_type": answer.content_type}
        response["body" if answer.is_json else "text"] = answer.body
        exchange = {"release": self.release, "action": action, "case": case, "user": user, "request": request, "response": response}
        self.exchanges[name] = redact(exchange)

    def unrecorded(self, excluded):
        """The release's actions without a recorded success for their plain call, the one without a case."""
        recorded = {name for name, exchange in self.exchanges.items() if is_success(exchange["response"])}
        return sorted(set(self.actions) - set(excluded) - recorded)

    def leaks(self):
        """The fixtures that hold a test user's token, or text that looks like a token or a password hash."""
        written = {name: json.dumps(exchange) for name, exchange in self.exchanges.items()}
        return sorted(name for name, text in written.items() if SECRET_TEXT.search(text) or any(token in text for token in self.tokens.values()))

    def write(self, wanted):
        """Writes the fixtures that `wanted` accepts. If it accepts all, those of an earlier recording are deleted first."""
        directory = FIXTURES / self.release
        names = [name for name in self.exchanges if wanted(name)]
        if len(names) == len(self.exchanges):
            shutil.rmtree(directory, ignore_errors=True)
        directory.mkdir(parents=True, exist_ok=True)
        for name in names:
            (directory / f"{name}.json").write_text(json.dumps(self.exchanges[name], indent=2, ensure_ascii=False) + "\n")
        return len(names)


def parts(release):
    return [int(part) for part in release.split(".")]


def described(value):
    if isinstance(value, Upload):
        return {"filename": value.filename, "media_type": value.media_type, "content": value.content.decode("latin-1")}
    return value


def is_success(response):
    return response["status"] == 200 and isinstance(response.get("body"), dict) and response["body"].get("success") is True


def kind_of(answer):
    """None for a success, otherwise the server's own name for the error, or how the answer differs from the envelope."""
    if answer.succeeded:
        return None
    if isinstance(answer.body, dict) and isinstance(answer.body.get("error"), dict):
        return answer.body["error"].get("__type")
    return "bare string" if answer.is_json and isinstance(answer.body, str) else "not CKAN"
