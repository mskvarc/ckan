"""Groups and organizations, their members and the generic members of a group."""

import uuid

from sites import Upload

LOGO = Upload("logo.png", b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89", "image/png")


def reads(recorder, kind):
    include = {
        "include_dataset_count": True,
        "include_extras": True,
        "include_users": True,
        "include_groups": True,
    }
    recorder.record(f"{kind}_list", {"limit": 5, "offset": 0, "sort": "name asc"})
    recorder.record(f"{kind}_list", {f"{kind}s": [f"seeded-{kind}"], "all_fields": True, **include}, case="full")
    recorder.record(f"{kind}_show", {"id": f"seeded-{kind}"})
    recorder.record(f"{kind}_show", {"id": f"seeded-{kind}", "include_datasets": True, "include_followers": True, **include}, case="options")
    recorder.record(f"{kind}_autocomplete", {"q": "seeded", "limit": 3})


def chosen_ids(recorder, kind):
    """Ids that a sysadmin sets, which from 2.11 have to be UUIDs."""
    recorder.record(f"{kind}_create", {"name": recorder.name(f"{kind}-id"), "id": str(uuid.uuid4())}, case="id")
    name = recorder.name(f"{kind}-id-no-uuid")
    refused = {"2.11": "Validation Error", "2.12": "Validation Error"}
    recorder.record(f"{kind}_create", {"name": name, "id": name}, case="id-no-uuid", error=refused)
    by_user = {"name": recorder.name(f"{kind}-id-by-user"), "id": str(uuid.uuid4())}
    recorder.record(f"{kind}_create", by_user, case="id-by-user", user="org-editor", error=refused)


def writes(recorder, kind):
    record = {
        "name": recorder.name(kind),
        "title": "Recorded",
        "description": "Invented.",
        "image_url": "https://example.org/logo.png",
        "extras": [{"key": "region", "value": "south"}],
        "users": [{"name": "org-editor", "capacity": "editor"}],
        "groups": [{"name": f"seeded-parent-{kind}"}],
    }
    identifier = recorder.record(f"{kind}_create", record)["id"]
    recorder.record(f"{kind}_create", case="upload", form={"name": recorder.name(f"{kind}-with-logo"), "image_upload": LOGO})
    recorder.record(f"{kind}_update", {**record, "id": identifier, "title": "Updated"})
    recorder.record(f"{kind}_patch", {"id": identifier, "description": "Patched."})
    recorder.record(f"{kind}_member_create", {"id": identifier, "username": "org-member", "role": "member"})
    recorder.record(f"{kind}_member_delete", {"id": identifier, "username": "org-member"})
    recorder.record(f"{kind}_delete", {"id": identifier})
    recorder.record(f"{kind}_purge", {"id": identifier})


def left_out(recorder, kind):
    """What an update and a patch do with lists that are left out or empty."""
    lists = {
        "extras": [{"key": "region", "value": "south"}],
        "users": [{"name": "org-editor", "capacity": "editor"}],
        "groups": [{"name": f"seeded-parent-{kind}"}],
    }
    record = recorder.must(f"{kind}_create", {"name": recorder.name(f"{kind}-lists"), "title": "Recorded", **lists})
    known = {"id": record["id"], "name": record["name"]}
    recorder.record(f"{kind}_patch", {"id": record["id"], "extras": []}, case="no-extras")
    recorder.record(f"{kind}_patch", {"id": record["id"], "extras": [{"key": "region", "value": "", "deleted": True}]}, case="deleted-extra")
    recorder.must(f"{kind}_update", {**known, **lists})
    recorder.record(f"{kind}_update", known, case="without-lists")
    recorder.must(f"{kind}_purge", {"id": record["id"]})


def images(recorder, kind):
    record = recorder.must(f"{kind}_create", {"name": recorder.name(f"{kind}-image")})
    known = {"id": record["id"], "name": record["name"]}
    recorder.record(f"{kind}_update", case="upload", form={**known, "image_upload": LOGO})
    recorder.record(f"{kind}_patch", case="upload", form={"id": record["id"], "image_upload": LOGO})
    # Neither the web interface nor the documentation tells you that the argument does nothing.
    recorder.record(f"{kind}_patch", {"id": record["id"], "clear_upload": True}, case="clear-upload")
    recorder.record(f"{kind}_patch", {"id": record["id"], "image_url": ""}, case="empty-image")
    recorder.must(f"{kind}_purge", {"id": record["id"]})


def deleted(recorder, kind):
    """What happens to the members, which depends on whether the call has the id or the name."""
    for by in ("id", "name"):
        users = [{"name": "org-editor", "capacity": "editor"}]
        record = recorder.must(f"{kind}_create", {"name": recorder.name(f"{kind}-deleted-by-{by}"), "users": users})
        if kind == "group":
            collected = {"name": recorder.name(f"collected-by-{by}"), "owner_org": "seeded-organization", "groups": [{"name": record["name"]}]}
            dataset = recorder.must("package_create", collected)["id"]
        recorder.must(f"{kind}_delete", {"id": record[by]})
        recorder.record(f"{kind}_show", {"id": record["id"]}, case=f"after-delete-by-{by}")
        if kind == "group":
            recorder.record("package_show", {"id": dataset}, case=f"after-group-delete-by-{by}")
            recorder.must("dataset_purge", {"id": dataset})
        recorder.must(f"{kind}_purge", {"id": record["id"]})


def mistaken_for_a_group(recorder):
    """The group actions remove an organization that `organization_delete` would keep because it has a dataset."""
    for action in ("delete", "purge"):
        organization = recorder.must("organization_create", {"name": recorder.name(f"mistaken-{action}")})["id"]
        dataset = recorder.must("package_create", {"name": recorder.name(f"mistaken-{action}-dataset"), "owner_org": organization})["id"]
        recorder.record(f"organization_{action}", {"id": organization}, case="with-dataset", error="Validation Error")
        recorder.record(f"group_{action}", {"id": organization}, case="organization")
        recorder.record("package_patch", {"id": dataset, "title": "Changed"}, case=f"after-group-{action}", error={"purge": "Validation Error"}.get(action))
        recorder.must("dataset_purge", {"id": dataset})


def members(recorder):
    recorder.record("member_list", {"id": "seeded-organization", "object_type": "user"})
    recorder.record("member_list", {"id": "seeded-group"}, case="every-type")
    recorder.record("member_list", {"id": "seeded-organization", "object_type": "user", "capacity": "admin"}, case="capacity")
    recorder.record("member_roles_list", {"group_type": "organization"})
    recorder.record("member_roles_list", {"group_type": "group"}, case="group")
    dataset = recorder.must("package_create", {"name": recorder.name("member"), "owner_org": "seeded-organization"})["name"]
    membership = {"id": "seeded-group", "object": dataset, "object_type": "package"}
    recorder.record("member_create", {**membership, "capacity": "public"})
    recorder.record("member_delete", membership)


def run(recorder):
    for kind in ("group", "organization"):
        reads(recorder, kind)
        writes(recorder, kind)
        chosen_ids(recorder, kind)
        left_out(recorder, kind)
        images(recorder, kind)
        deleted(recorder, kind)
        # Releases before 2.11 ignore the argument.
        recorder.record(f"{kind}_show", {"id": f"seeded-{kind}", "include_member_count": True}, case="member-count")
    mistaken_for_a_group(recorder)
    managed = {"name": recorder.name("managed"), "users": [{"name": "org-admin", "capacity": "admin"}]}
    organization = recorder.must("organization_create", managed)["id"]
    extras = [{"id": str(uuid.uuid4()), "key": "region", "value": "north"}]
    recorder.record("organization_patch", {"id": organization, "extras": extras}, case="extra-id")
    # An administrator of the organization isn't a sysadmin.
    recorder.record("organization_patch", {"id": organization, "extras": extras}, case="extra-id-by-admin", user="org-admin", error={"2.12": "Validation Error"})
    recorder.record("group_list_authz")
    recorder.record("group_list_authz", {"am_member": True}, case="member", user="org-member")
    # 2.10 ignores both arguments and always counts the datasets.
    recorder.record("group_list_authz", {"include_dataset_count": True, "include_member_count": True}, case="counts")
    recorder.record("group_list_authz", {"include_dataset_count": False}, case="no-dataset-count")
    recorder.record("organization_list_for_user", {"include_member_count": True}, case="member-count", user="org-admin")
    recorder.record("group_package_show", {"id": "seeded-group", "limit": 5})
    recorder.record("organization_list_for_user", {"permission": "create_dataset", "include_dataset_count": True}, user="org-editor")
    recorder.record("organization_list_for_user", {"id": "org-admin", "permission": "manage_group"}, case="another-user")
    members(recorder)
