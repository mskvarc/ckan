"""Fields that a site leaves empty, or fills with something odd, although nearly every record has a value there.

A caller can write some of these. Others exist only in an old database, where a release added the column and left it
empty in the rows that were already there. CKAN offers no way to write such a row, so the scenario creates one and
empties the columns.
"""

from sites import PASSWORD


def written_by_a_caller(recorder):
    dataset = recorder.must("package_create", {"name": recorder.name("odd"), "owner_org": "seeded-organization", "resources": [{"url": "a.csv"}]})
    recorder.record("package_patch", {"id": dataset["id"], "extras": [{"key": "empty", "value": None}]}, case="null-extra")
    recorder.record("resource_patch", {"id": dataset["resources"][0]["id"], "size": -1}, case="negative-size")
    other = recorder.must("package_create", {"name": recorder.name("odd-other"), "owner_org": "seeded-organization"})
    related = {"subject": dataset["name"], "object": other["name"], "type": "links_to", "comment": None}
    recorder.record("package_relationship_create", related, case="null-comment")
    recorder.record("package_relationships_list", {"id": dataset["name"]}, case="null-comment")
    for created in (dataset, other):
        recorder.must("dataset_purge", {"id": created["id"]})


def left_by_an_old_database(recorder):
    organization = recorder.must("organization_create", {"name": recorder.name("old-organization")})
    resource = {"url": "https://example.org/old.csv", "name": recorder.name("old-resource"), "format": "CSV", "hash": "0123456789abcdef"}
    old = {"owner_org": organization["id"], "extras": [{"key": "empty", "value": "a"}], "resources": [resource]}
    dataset = recorder.must("package_create", {"name": recorder.name("old"), **old})
    resource_id = dataset["resources"][0]["id"]
    empty(recorder, "group", organization["id"], ["title", "description", "image_url", "created", "approval_status", "is_organization"])
    empty(recorder, "resource", resource_id, ["format", "hash", "position", "created", "metadata_modified"])
    # This search leaves out a dataset that doesn't say who may see it, while the search index has it among the public
    # ones.
    recorder.record("resource_search", {"query": f"name:{resource['name']}"}, case="old-database")
    empty(recorder, "package", dataset["id"], ["private"])
    if recorder.before("2.12"):
        # 2.12 keeps the extras in the dataset, and its database refuses one that isn't text.
        recorder.site.sql(f"UPDATE package_extra SET value = NULL WHERE package_id = '{dataset['id']}'")
    recorder.site.ckan("search-index", "rebuild", dataset["name"])
    recorder.record("package_show", {"id": dataset["name"]}, case="old-database")
    search = {"fq_list": [f"name:{dataset['name']}"]}
    recorder.record("package_search", search, case="old-database")
    recorder.record("package_search", {**search, "use_default_schema": True}, case="old-database-default-schema")
    recorder.record("resource_show", {"id": resource_id}, case="old-database")

    # CKAN can't index a dataset without these two, so no search finds it.
    recorder.site.ckan("search-index", "clear", dataset["name"])
    empty(recorder, "package", dataset["id"], ["state", "metadata_created"])
    recorder.record("package_show", {"id": dataset["name"]}, case="old-database-not-indexed")

    recorder.must("dataset_purge", {"id": dataset["id"]})
    recorder.site.sql(f"UPDATE \"group\" SET is_organization = true WHERE id = '{organization['id']}'")
    recorder.must("organization_purge", {"id": organization["id"]})


def groups_of_an_old_database(recorder):
    """A group and an organization without a value in any column that can be empty, and a parent without one either."""
    empties = ["title", "description", "image_url", "created", "approval_status"]
    for kind in ("group", "organization"):
        parent = recorder.must(f"{kind}_create", {"name": recorder.name(f"old-parent-{kind}")})
        lists = {"groups": [{"name": parent["name"]}], "users": [{"name": "org-member", "capacity": "member"}]}
        record = recorder.must(f"{kind}_create", {"name": recorder.name(f"old-{kind}-shown"), **lists})
        for identifier in (parent["id"], record["id"]):
            empty(recorder, "group", identifier, empties)
        recorder.record(f"{kind}_show", {"id": record["name"]}, case="old-database")
        recorder.record(f"{kind}_list", {f"{kind}s": [record["name"]], "all_fields": True}, case="old-database")
        recorder.record(f"{kind}_patch", {"id": record["name"], "extras": [{"key": "region", "value": "north"}]}, case="old-database")
        if kind == "organization":
            recorder.record("organization_list_for_user", {"permission": "read"}, case="old-database", user="org-member")
        empty(recorder, "group", record["id"], ["state"])
        recorder.record(f"{kind}_show", {"id": record["name"]}, case="old-database-without-state")
        for identifier in (record["id"], parent["id"]):
            recorder.must(f"{kind}_purge", {"id": identifier})


def user_of_an_old_database(recorder):
    name = recorder.name("old-user")
    user = recorder.must("user_create", {"name": name, "email": f"{name}@example.org", "password": PASSWORD, "fullname": "Olive Old"})
    recorder.must("api_token_create", {"user": name, "name": "recorded"})
    # The columns `sysadmin` and `activity_streams_email_notifications` are only empty when something other than CKAN
    # wrote the row.
    empties = ["fullname", "about", "email", "created", "last_active", "image_url", "sysadmin", "activity_streams_email_notifications"]
    empty(recorder, "user", user["id"], empties)
    recorder.site.sql(f"UPDATE api_token SET name = NULL, created_at = NULL WHERE user_id = '{user['id']}'")
    recorder.record("user_show", {"id": name}, case="old-database")
    recorder.record("user_list", {"q": name}, case="old-database")
    recorder.record("user_autocomplete", {"q": name}, case="old-database")
    recorder.record("user_patch", {"id": name, "about": "Patched."}, case="old-database", error="Validation Error")
    recorder.record("api_token_list", {"user_id": name}, case="old-database")
    recorder.must("user_delete", {"id": name})


def task_status_without_a_time(recorder):
    status = {"entity_id": recorder.name("old-entity"), "entity_type": "resource", "task_type": "recorded", "key": "old", "value": "1"}
    created = recorder.must("task_status_update", status)
    empty(recorder, "task_status", created["id"], ["last_updated"])
    recorder.record("task_status_show", {"id": created["id"]}, case="old-database")
    recorder.must("task_status_delete", {"id": created["id"]})


def activity_of_an_old_database(recorder):
    dataset = recorder.must("package_create", {"name": recorder.name("old-active"), "owner_org": "seeded-organization"})
    activity = recorder.must("package_activity_list", {"id": dataset["id"]})[0]
    empty(recorder, "activity", activity["id"], ["timestamp", "user_id", "activity_type", "data"])
    recorder.record("package_activity_list", {"id": dataset["id"]}, case="old-database")
    empty(recorder, "activity", activity["id"], ["object_id"])
    recorder.record("activity_show", {"id": activity["id"]}, case="old-database")
    recorder.site.sql(f"DELETE FROM activity WHERE id = '{activity['id']}'")
    recorder.must("dataset_purge", {"id": dataset["id"]})


def empty(recorder, table, record, columns):
    """Empties columns of one row."""
    emptied = ", ".join(f"{column} = NULL" for column in columns)
    recorder.site.sql(f'UPDATE "{table}" SET {emptied} WHERE id = \'{record}\'')


def run(recorder):
    written_by_a_caller(recorder)
    left_by_an_old_database(recorder)
    groups_of_an_old_database(recorder)
    user_of_an_old_database(recorder)
    task_status_without_a_time(recorder)
    activity_of_an_old_database(recorder)
