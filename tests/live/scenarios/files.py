"""The files of CKAN 2.12."""

from sites import Upload

TEXT = Upload("recorded.txt", b"An invented file.\n", "text/plain")


def run(recorder):
    if not recorder.has("file_create"):
        recorder.record("file_show", {"id": "any"}, case="older-site", error="bare string")
        return
    created = recorder.record("file_create", form={"name": f"{recorder.name('file')}.txt", "storage": "default", "upload": TEXT})
    recorder.record("file_show", {"id": created["id"]})
    recorder.record("file_rename", {"id": created["id"], "name": "renamed.txt"})
    recorder.record("file_pin", {"id": created["id"]})
    owner = {"owner_id": recorder.must("package_show", {"id": "seeded-dataset"})["id"], "owner_type": "package"}
    recorder.record("file_ownership_transfer", {"id": created["id"], **owner}, case="pinned", error="Validation Error")
    recorder.record("file_unpin", {"id": created["id"]})
    recorder.record("file_ownership_transfer", {"id": created["id"], **owner, "force": True, "pin": True})
    recorder.record("file_owner_scan", {**owner, "start": 0, "rows": 5, "sort": [["created", "desc"], ["name", "asc"]]})
    recorder.record("file_owner_scan", {**owner, "owner_id": "seeded-dataset"}, case="by-name")
    recorder.record("file_owner_scan", case="own", user="org-editor")
    # CKAN changes the name, and refuses the file if it already has one with that name.
    odd = Upload("Übersicht 2025 (neu).TXT", b"An invented file.\n", "text/plain")
    unnamed = recorder.record("file_create", case="unnamed", form={"storage": "default", "upload": odd})
    recorder.record("file_create", case="again", form={"storage": "default", "upload": odd}, error="Validation Error")
    recorder.must("file_delete", {"id": unnamed["id"]})
    recorder.record("file_delete", {"id": created["id"]})
    location = f"{recorder.name('untracked')}.txt"
    recorder.site.untracked_file(location, "An untracked file.")
    registered = recorder.record("file_register", {"location": location, "storage": "default"})
    recorder.must("file_delete", {"id": registered["id"]})
