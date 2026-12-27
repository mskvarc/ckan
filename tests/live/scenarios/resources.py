"""Resources and their views."""

import uuid

from sites import Upload

# The storage that 2.12 derives from the default one refuses to overwrite a file.
KEEPS_FILES = {"2.12": "Validation Error"}
CSV = Upload("recorded.csv", b"station,reading\nNorth,1.5\n", "text/csv")


def resources(recorder, dataset):
    recorder.record("resource_show", {"id": recorder.resources["file"]})
    recorder.record("resource_show", {"id": recorder.resources["link"]}, case="link")
    recorder.record("resource_show", {"id": recorder.resources["table"]}, case="table")
    recorder.record("resource_search", {"query": "name:link", "order_by": "name", "limit": 5, "offset": 0})
    recorder.record("resource_search", {"query": ["name:file", "format:csv"]}, case="several-terms")
    recorder.record("format_autocomplete", {"q": "cs", "limit": 5})
    link = {
        "package_id": dataset,
        "url": "https://example.org/created.csv",
        "name": "created",
        "description": "A link.",
        "format": "csv",
        "hash": "0123456789abcdef",
        "size": 1024,
        "mimetype": "text/csv",
        "mimetype_inner": "text/csv",
        "resource_type": "file",
        "cache_url": "https://example.org/cache/created.csv",
        "cache_last_updated": "2025-01-01T00:00:00",
        "last_modified": "2025-01-02T00:00:00",
        "portal_field": "kept",
    }
    created = recorder.record("resource_create", link)
    recorder.record("resource_create", case="upload", form={"package_id": dataset, "name": "uploaded", "upload": CSV})
    recorder.record("resource_update", {"id": created["id"], "url": "https://example.org/updated.csv", "name": "updated"})
    form = {"id": created["id"], "name": "updated", "upload": CSV}
    recorder.record("resource_update", case="upload", form=form)
    recorder.record("resource_update", case="replaced-upload", form=form, error=KEEPS_FILES)
    recorder.record("resource_patch", {"id": created["id"], "description": "Patched."})
    link = recorder.must("resource_create", {"package_id": dataset, "name": "linked", "url": "https://example.org/linked.csv"})
    recorder.record("resource_patch", case="upload", form={"id": link["id"], "upload": CSV})
    recorder.record("resource_patch", case="replaced-upload", form={"id": link["id"], "upload": CSV}, error=KEEPS_FILES)
    recorder.record("resource_delete", {"id": created["id"]})
    clearing(recorder, dataset)


def clearing(recorder, dataset):
    """What a patch does with `null` and with an empty text, for each resource field that can be empty."""
    fields = {
        "name": "cleared",
        "description": "A link.",
        "format": "CSV",
        "hash": "0123456789abcdef",
        "size": 1024,
        "mimetype": "text/csv",
        "mimetype_inner": "text/csv",
        "resource_type": "file",
        "url_type": "portal",
        "cache_url": "https://example.org/cache/created.csv",
        "cache_last_updated": "2025-01-01T00:00:00",
        "last_modified": "2025-01-02T00:00:00",
    }
    created = recorder.must("resource_create", {"package_id": dataset, "url": "https://example.org/cleared.csv", **fields})
    recorder.record("resource_patch", {"id": created["id"], **dict.fromkeys(fields)}, case="null")
    recorder.must("resource_patch", {"id": created["id"], **fields})
    recorder.record("resource_patch", {"id": created["id"], **dict.fromkeys(fields, "")}, case="empty")


def views(recorder, dataset):
    resource = recorder.must("resource_create", form={"package_id": dataset, "name": "viewed", "upload": CSV})["id"]
    view = {"resource_id": resource, "title": "Recorded view", "description": "The file as text.", "view_type": "text_view"}
    first = recorder.record("resource_view_create", view)["id"]
    # The table view has fields of its own, which come back next to the ones every view has.
    configured = {"resource_id": resource, "title": "Table", "view_type": "datatables_view", "responsive": True, "ellipsis_length": 40}
    second = recorder.record("resource_view_create", configured, case="configured")["id"]
    # 2.10 doesn't take an id. Later releases take one from a sysadmin.
    chosen = {**view, "id": str(uuid.uuid4())}
    recorder.record("resource_view_create", chosen, case="id", error={"2.10": "Validation Error"})
    recorder.record("resource_view_create", {**view, "id": str(uuid.uuid4())}, case="id-by-editor", user="org-editor", error="Validation Error")
    recorder.record("resource_view_show", {"id": second})
    recorder.record("resource_view_list", {"id": resource})
    recorder.record("resource_view_update", {"id": first, "title": "Changed view", "description": "Changed."})
    order = [view["id"] for view in recorder.must("resource_view_list", {"id": resource})]
    recorder.record("resource_view_reorder", {"id": resource, "order": order[::-1]})
    recorder.record("resource_view_delete", {"id": first})

    image = {"package_id": dataset, "name": "picture", "url": "https://example.org/picture.png", "format": "PNG"}
    picture = recorder.must("resource_create", image)
    # Creating the resource also made its default view, so we remove it for the actions that make it again.
    recorder.record("resource_view_clear", {"view_types": ["image_view"]})
    recorder.record("resource_create_default_resource_views", {"resource": picture, "create_datastore_views": False})
    recorder.must("resource_view_clear", {"view_types": ["image_view"]})
    package = recorder.must("package_show", {"id": dataset})
    recorder.record("package_create_default_resource_views", {"package": package, "create_datastore_views": False})


def run(recorder):
    dataset = recorder.must("package_create", {"name": recorder.name("resources"), "owner_org": "seeded-organization"})["id"]
    resources(recorder, dataset)
    views(recorder, dataset)
