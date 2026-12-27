"""The site itself: its status and settings, its licenses, its background jobs and its task statuses."""

import json

from scenarios.organizations import LOGO

# Licenses the way real portals have them in their files: with booleans, with fields missing, and with fields of their
# own.
LICENSES = [
    {
        "id": "open-example",
        "title": "Open example license",
        "url": "https://example.org/open",
        "status": "active",
        "family": "Example",
        "maintainer": "Example Foundation",
        "is_generic": False,
        "domain_content": "True",
        "domain_data": True,
        "domain_software": "false",
        "od_conformance": "approved",
        "date_created": "2005-01-01",
        "legacy_ids": ["open-example-1.0"],
        "title_fr": "Licence ouverte",
    },
    {"id": "bare-example"},
    {"id": "null-example", "title": None, "url": None, "status": None, "is_generic": None, "od_conformance": None},
]


def site(recorder):
    recorder.record("status_show")
    # The test sites hide their version from everyone but sysadmins.
    recorder.record("status_show", case="hidden-version", user=None)
    recorder.record("site_read")
    recorder.record("help_show", {"name": "status_show"})
    recorder.record("help_show", {"name": "datapusher_hook"}, case="plugin")
    licenses(recorder)
    recorder.record("config_option_list")
    recorder.record("config_option_update", {"ckan.site_description": "Recorded"})
    recorder.record("config_option_show", {"key": "ckan.site_description"})
    # Releases before 2.12 don't allow a logo unless the site lists the file types it takes.
    refused = {"2.10": "Validation Error", "2.11": "Validation Error"}
    recorder.record("config_option_update", case="upload", form={"logo_upload": LOGO}, error=refused)
    # The answer to the upload has the file's name, while this one has its address.
    recorder.record("config_option_show", {"key": "ckan.site_logo"}, case="logo")
    recorder.record("config_option_update", {"clear_logo_upload": True}, case="clear-logo")
    recorder.record("config_option_show", {"key": "ckan.site_logo"}, case="after-clear-logo")
    recorder.record("config_option_update", {"ckan.site_description": "", "ckan.site_logo": ""}, case="empty")
    recorder.record("config_option_show", {"key": "ckan.site_logo"}, case="empty")
    # The option is gone in 2.11. We send its default, so the 2.10 site stays as it was.
    gone = {"2.11": "Validation Error", "2.12": "Validation Error"}
    recorder.record("config_option_update", {"ckan.homepage_style": "1"}, case="homepage-style", error=gone)
    recorder.record("config_option_update", {"no.such.option": "x"}, case="unknown", error="Validation Error")
    recorder.record("config_option_show", {"key": "no.such.option"}, case="unknown", error="Validation Error")


def licenses(recorder):
    recorder.record("license_list")

    def with_file(entries):
        recorder.site.write_file("/tmp/licenses.json", json.dumps(entries))
        return {"licenses_group_url": "file:///tmp/licenses.json"}

    recorder.record("license_list", case="from-file", settings=with_file(LICENSES))
    # CKAN looks for a dataset's license by comparing the ids one after the other.
    dataset = {"name": recorder.name("licensed"), "owner_org": "seeded-organization", "license_id": "open-example"}
    without_id = with_file([{"title": "No id"}, *LICENSES])
    recorder.record("package_create", dataset, case="license-without-id", settings=without_id, error="Internal Server Error")


def jobs(recorder):
    recorder.must("job_clear")
    # The test sites run no worker, so these stay in their queues.
    for queue in ("default", "default", "recorded"):
        recorder.site.ckan("jobs", "test", queue)
    listed = recorder.record("job_list", {"queues": ["default", "recorded"]})
    # Releases before 2.12 ignore both arguments and return every job in full.
    recorder.record("job_list", {"limit": 1}, case="limit")
    recorder.record("job_list", {"ids_only": True}, case="ids")
    recorder.record("job_show", {"id": listed[0]["id"]})
    recorder.record("job_cancel", {"id": listed[0]["id"]})
    recorder.record("job_clear", {"queues": ["no-such-queue"]}, case="unknown-queue")
    recorder.record("job_list", case="after-clear-of-unknown-queue")
    recorder.record("job_clear", {"queues": ["recorded"]})
    # A worker does what's left in the queue, and the site still knows the job afterwards.
    recorder.site.ckan("jobs", "worker", "--burst", "default")
    recorder.record("job_list", {"queues": ["default"]}, case="done")
    recorder.record("job_show", {"id": listed[1]["id"]}, case="done")
    recorder.record("job_cancel", {"id": listed[1]["id"]}, case="done")
    recorder.site.ckan("jobs", "test", "default")
    recorder.record("job_clear", case="every-queue")
    recorder.record("job_list", case="after-clear")


def task_statuses(recorder):
    status = {
        "entity_id": recorder.resources["link"],
        "entity_type": "resource",
        "task_type": recorder.name("task"),
        "key": "recorded",
        "value": "1",
        "state": "pending",
        "error": "none",
        "last_updated": "2025-01-01T00:00:00",
    }
    created = recorder.record("task_status_update", status)
    recorder.record("task_status_update_many", {"data": [{**status, "key": "first"}, {**status, "key": "second"}]})
    recorder.record("task_status_show", {"id": created["id"]})
    keyed = {"entity_id": status["entity_id"], "task_type": status["task_type"], "key": "first"}
    recorder.record("task_status_show", keyed, case="entity")
    recorder.record("task_status_delete", {"id": created["id"]})
    alone = {name: status[name] for name in ("entity_id", "entity_type", "task_type")}
    # A status with only what CKAN can't do without, and then one without the value, which the documentation calls
    # optional.
    recorder.record("task_status_update", {**alone, "key": "alone", "value": "1"}, case="value-alone")
    recorder.record("task_status_update", {**alone, "key": "nothing"}, case="without-value", error="Internal Server Error")
    # The status keeps the time it was given earlier, and also its state and error.
    recorder.record("task_status_update", {**alone, "key": "first", "value": "2"}, case="without-time")
    # The first of the two is saved, even though the second is refused.
    several = [{**alone, "key": "before", "value": "1"}, {**alone, "key": "", "value": "1"}]
    recorder.record("task_status_update_many", {"data": several}, case="refused", error="Validation Error")
    recorder.record("task_status_show", {**keyed, "key": "before"}, case="after-refused")


def run(recorder):
    site(recorder)
    jobs(recorder)
    task_statuses(recorder)
