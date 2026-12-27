"""Users and their API tokens."""

import uuid

from scenarios.organizations import LOGO
from sites import ADMIN, PASSWORD


def reads(recorder):
    recorder.record("user_list", {"q": "org-", "order_by": "name"})
    recorder.record("user_list", {"all_fields": False, "include_site_user": True}, case="names")
    recorder.record("user_list", {"email": "org-editor@example.org"}, case="email")
    recorder.record("user_list", {"email": "ORG-EDITOR@example.org"}, case="email-in-capitals")
    recorder.record("user_list", {"q": "org-"}, case="anonymous", user=None)
    names = {"all_fields": False, "order_by": "number_created_packages"}
    recorder.record("user_list", names, case="names-by-dataset-count", error="Internal Server Error")
    recorder.record("user_show", {"id": "org-editor"})
    include = {"include_datasets": True, "include_num_followers": True, "include_password_hash": True, "include_plugin_extras": True}
    recorder.record("user_show", {"id": "org-editor", **include}, case="options")
    recorder.record("user_show", {"id": "org-editor"}, case="another-user", user="outsider")
    recorder.record("user_show", {}, case="self", user="org-editor")
    recorder.record("user_show", {}, case="nobody", user=None, error="Not Found Error")
    recorder.record("user_autocomplete", {"q": "org", "limit": 3})
    recorder.record("user_autocomplete", {"q": "outsider@example.org"}, case="email")
    recorder.record("user_autocomplete", {"q": "org-", "ignore_self": True}, case="without-self", user="org-editor")


def writes(recorder):
    account = {
        "name": recorder.name("user"),
        "email": f"{recorder.name('user')}@example.org",
        "password": PASSWORD,
        "fullname": "Rita Recorded",
        "about": "Invented.",
        "image_url": "https://example.org/rita.png",
        "plugin_extras": {"recorder": {"note": "kept"}},
    }
    identifier = recorder.record("user_create", account)["id"]
    recorder.record("user_create", case="upload", form={**{key: account[key].replace("user", "user-with-picture") for key in ("name", "email")}, "password": PASSWORD, "image_upload": LOGO})
    # Releases before 2.11 don't know the argument, and create the user without a token.
    label = recorder.name("user-with-token")
    recorder.record("user_create", {"name": label, "email": f"{label}@example.org", "password": PASSWORD, "with_apitoken": True}, case="with-token")
    label = recorder.name("user-id")
    recorder.record("user_create", {"name": label, "email": f"{label}@example.org", "password": PASSWORD, "id": str(uuid.uuid4())}, case="id")
    label = recorder.name("user-id-no-uuid")
    refused = {"2.11": "Validation Error", "2.12": "Validation Error"}
    recorder.record("user_create", {"name": label, "email": f"{label}@example.org", "password": PASSWORD, "id": label}, case="id-no-uuid", error=refused)
    recorder.record("user_update", {"id": identifier, "name": account["name"], "email": account["email"], "fullname": "Rita Updated"})
    recorder.record("user_patch", {"id": identifier, "about": "Patched."})
    recorder.record("user_patch", {"id": identifier, "password": f"{PASSWORD}-changed"}, case="password")
    known = {"id": identifier, "email": account["email"]}
    recorder.record("user_update", case="upload", form={**known, "name": account["name"], "image_upload": LOGO})
    recorder.record("user_patch", case="upload", form={"id": identifier, "image_upload": LOGO})
    # The documentation refers to `user_create` for this argument, and that's the only action that reads it.
    recorder.record("user_update", {"id": identifier, "name": account["name"], "email": account["email"], "with_apitoken": True}, case="with-token")
    recorder.record("user_patch", {"id": identifier, "with_apitoken": True}, case="with-token")
    invitation = {"email": f"{recorder.name('invited')}@example.org", "group_id": "seeded-organization", "role": "member"}
    recorder.record("user_invite", invitation)
    recorder.record("user_patch", {"id": identifier, "name": recorder.name("user-renamed")}, case="name", error={"2.10": "Validation Error"})
    recorder.record("user_delete", {"id": identifier})


def api_tokens(recorder):
    recorder.record("api_token_create", {"user": "org-editor", "name": "recorded"}, user="org-editor")
    # The test site runs without the plugin, because the plugin would refuse every token that doesn't say how long it
    # works.
    with_plugin = {"ckan.plugins": " ".join(["expire_api_token", *recorder.site.release["plugins"]])}
    expiring = {"user": "org-editor", "name": "recorded", "expires_in": 3600, "unit": 1}
    recorder.record("api_token_create", expiring, case="expiring", user="org-editor", settings=with_plugin)
    without = {"user": "org-editor", "name": "recorded"}
    recorder.record("api_token_create", without, case="without-lifetime", user="org-editor", settings=with_plugin, error="Validation Error")
    recorder.record("api_token_list", {"user_id": "org-editor"}, user="org-editor")
    tokens = recorder.must("api_token_list", {"user_id": "org-editor"}, ADMIN)
    newest = max(tokens, key=lambda token: token["created_at"])
    recorder.record("api_token_revoke", {"jti": newest["id"]}, user="org-editor")
    another = recorder.must("api_token_create", {"user": "org-editor", "name": "recorded"}, "org-editor")["token"]
    recorder.record("api_token_revoke", {"token": another}, case="token", user="org-editor")


def run(recorder):
    reads(recorder)
    writes(recorder)
    api_tokens(recorder)
