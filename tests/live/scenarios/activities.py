"""The activity streams. The last call on 2.12 deletes every activity on the site."""

import datetime


def seconds(activity):
    """When the activity happened, in seconds since 1970: CKAN takes that, although it answers with a date and time."""
    return datetime.datetime.fromisoformat(activity["timestamp"]).replace(tzinfo=datetime.UTC).timestamp()


def date_back(recorder, activity, day):
    """Moves an activity to another day behind CKAN's back, because no call does that."""
    recorder.site.sql(f"UPDATE activity SET timestamp = '{day}' WHERE id = '{activity}'")


def run(recorder):
    dataset = recorder.must("package_create", {"name": recorder.name("active"), "owner_org": "seeded-organization", "title": "Before"}, user="org-editor")
    recorder.must("package_patch", {"id": dataset["id"], "title": "After"}, user="org-editor")
    recorder.must("package_patch", {"id": dataset["id"], "title": "Later"}, user="org-editor")
    listed = recorder.record("package_activity_list", {"id": dataset["id"]})
    narrowed = {
        "id": dataset["id"],
        "limit": 1,
        "offset": 0,
        "include_hidden_activity": True,
        "activity_types": ["changed package"],
    }
    recorder.record("package_activity_list", narrowed, case="narrowed")
    recorder.record("package_activity_list", {"id": dataset["id"], "exclude_activity_types": ["new package"]}, case="excluded-types")
    recorder.record("package_activity_list", {"id": dataset["id"], "before": seconds(listed[0]), "limit": 1}, case="before")
    recorder.record("package_activity_list", {"id": dataset["id"], "after": seconds(listed[-1]), "limit": 1}, case="after")
    recorder.record("package_activity_list", {"id": dataset["id"], "after": listed[-1]["timestamp"]}, case="iso-timestamp", error="Validation Error")
    recorder.record("user_activity_list", {"id": "org-editor", "limit": 3})
    recorder.record("group_activity_list", {"id": "seeded-group", "limit": 3})
    recorder.record("organization_activity_list", {"id": "seeded-organization", "limit": 3})
    recorder.record("recently_changed_packages_activity_list", {"limit": 2, "offset": 0})
    # Arguments that only `package_activity_list` reads.
    ignored = {"id": "seeded-organization", "limit": 1, "exclude_activity_types": ["changed package", "new resource view"]}
    recorder.record("organization_activity_list", ignored, case="excluded-types")
    recorder.record("user_activity_list", {"id": "org-editor", "limit": 1, "activity_types": ["new user"]}, case="narrowed")

    recorder.must("follow_dataset", {"id": dataset["id"]}, user="collaborator")
    recorder.must("package_patch", {"id": dataset["id"], "title": "Followed"}, user="org-editor")
    recorder.record("dashboard_activity_list", {"limit": 3, "offset": 0}, user="collaborator")
    recorder.record("dashboard_new_activities_count", user="collaborator")
    recorder.record("dashboard_mark_activities_old", user="collaborator")
    recorder.record("send_email_notifications")

    changed = listed[0]["id"]
    recorder.record("activity_show", {"id": changed})
    recorder.record("activity_data_show", {"id": changed, "object_type": "package"})
    recorder.record("activity_data_show", {"id": changed}, case="whole")
    for diff_type in ("unified", "context", "html"):
        arguments = {"id": changed, "object_type": "package", "diff_type": diff_type}
        recorder.record("activity_diff", arguments, case=None if diff_type == "unified" else diff_type)
    user = recorder.must("user_show", {"id": "org-editor"})["id"]
    made = {"user_id": user, "object_id": dataset["id"], "activity_type": "changed package", "data": {"package": {"title": "Invented"}}}
    created = recorder.record("activity_create", made)

    # 2.10 ignores the labels, which say who may see the activity.
    recorder.record("activity_create", {**made, "permission_labels": ["public"]}, case="permission-labels")

    recorder.record("activity_create", made, case="turned-off", settings={"ckan.activity_streams_enabled": False})

    recorder.record("activity_delete_counts")
    recorder.record("activity_delete", {"id": created["id"]})
    if recorder.has("activity_delete"):
        # One is in the range, and the other is only old.
        for day in ("2001-01-15", "2001-03-15"):
            date_back(recorder, recorder.must("activity_create", made)["id"], day)
    january = {"start_date": "2001-01-01T00:00:00", "end_date": "2001-02-01T00:00:00"}
    recorder.record("activity_delete", {**january, "batch_size": 100}, case="range")
    recorder.record("activity_delete", {"offset_days": 1}, case="offset")
    recorder.record("activity_delete", case="no-criteria", error="Validation Error" if recorder.has("activity_delete") else "bare string")
    if recorder.has("activity_delete"):
        # One activity is in the range, but those of all datasets are deleted.
        date_back(recorder, listed[-1]["id"], "2001-01-15")
        recorder.record("package_activity_list", {"id": dataset["id"], "activity_types": ["changed package"]}, case="before-range-with-keep")
        recorder.record("activity_delete", {**january, "keep": 1}, case="range-with-keep")
        recorder.record("package_activity_list", {"id": dataset["id"], "activity_types": ["changed package"]}, case="after-range-with-keep")
        always = {"start_date": "1970-01-01T00:00:00", "end_date": "9999-12-31T00:00:00"}
        recorder.record("activity_delete", {**always, "keep": 1}, case="keep")
    recorder.record("activity_delete_all", {"batch_size": 100})
