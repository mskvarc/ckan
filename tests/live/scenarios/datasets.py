"""Datasets and the relationships between them."""

import uuid

from scenarios.resources import KEEPS_FILES
from sites import ADMIN, Upload

WRITTEN_BY_THE_SITE = {"metadata_modified", "package_id", "position", "state"}


def draft(recorder, label, **changes):
    """A dataset with every field an input document has."""
    return {
        "name": recorder.name(label),
        "title": "Recorded dataset",
        "notes": "An invented dataset.",
        "url": "https://example.org/dataset",
        "version": "1.0",
        "author": "Ada Author",
        "author_email": "ada.author@example.org",
        "maintainer": "Mika Maintainer",
        "maintainer_email": "mika.maintainer@example.org",
        "license_id": "cc-by",
        "private": False,
        "state": "active",
        "type": "dataset",
        "owner_org": "seeded-organization",
        "resources": [
            {"name": "first", "url": "https://example.org/first.csv", "format": "CSV", "description": "The first file.", "mimetype": "text/csv", "size": 12},
            {"name": "second", "url": "https://example.org/second.json", "format": "JSON", "portal_field": "kept"},
        ],
        "tags": [{"name": "recorded"}, {"name": "air quality"}],
        "groups": [{"name": "seeded-group"}],
        "extras": [{"key": "frequency", "value": "monthly"}],
        **changes,
    }


def reads(recorder):
    recorder.record("package_search", {"q": "name:seeded-dataset"})
    recorder.record("package_search", {"q": "seeded"}, case="anonymous", user=None)
    faceted = {"rows": 0, "facet.field": ["organization", "tags"], "facet.limit": 5, "facet.mincount": 1}
    recorder.record("package_search", faceted, case="facets")
    narrowed = {
        "q": "*:*",
        "fq_list": ["organization:seeded-organization", "state:active"],
        "sort": "metadata_modified desc",
        "rows": 2,
        "start": 0,
        "include_drafts": True,
        "include_deleted": True,
        "include_private": True,
        "use_default_schema": True,
    }
    recorder.record("package_search", narrowed, case="narrowed")
    recorder.record("package_search", {"q": "nothing-has-this-name"}, case="none")
    recorder.record("package_show", {"id": "seeded-dataset"})
    recorder.record("package_show", {"id": "seeded-dataset", "use_default_schema": True, "include_plugin_data": True}, case="options")
    recorder.record("package_show", {"id": "seeded-private-dataset"}, case="private", user="org-member")
    recorder.record("package_list")
    recorder.record("package_list", {"limit": 1, "offset": 1}, case="page")
    recorder.record("package_autocomplete", {"q": "seeded", "limit": 3})
    recorder.record("current_package_list_with_resources", {"limit": 2, "offset": 0})


def writes(recorder):
    created = recorder.record("package_create", draft(recorder, "dataset", plugin_data={"recorder": {"note": "kept"}}))
    recorder.record("package_create", {"name": recorder.name("smallest"), "owner_org": "seeded-organization"}, case="smallest", user="org-editor")
    identifier = created["id"]
    recorder.record("package_patch", {"id": identifier, "title": "Patched title"})
    recorder.record("package_patch", {"id": identifier, "extras": [], "notes": ""}, case="cleared")
    # A client sends a resource back without the fields that only the site writes.
    kept = {key: value for key, value in created["resources"][0].items() if key not in WRITTEN_BY_THE_SITE and value is not None}
    replaced = draft(recorder, "dataset", id=identifier, title="Updated title", resources=[kept])
    recorder.record("package_update", replaced)
    unchanged = recorder.must("package_show", {"id": identifier})
    recorder.record("package_update", unchanged, case="unchanged")
    without = {key: value for key, value in unchanged.items() if key != "resources"}
    recorder.record("package_update", without, case="without-resources")
    recorder.record("package_show", {"id": identifier}, case="after-update-without-resources")

    dataset = recorder.must("package_create", draft(recorder, "revised"))
    first, second = (resource["id"] for resource in dataset["resources"])
    revision = {"match__id": dataset["id"], "match__title": "Recorded dataset", "filter": ["-notes"], "update__title": "Revised"}
    recorder.record("package_revise", revision)
    nested = {"match": {"id": dataset["id"], "title": "Revised"}, "update": {"title": "Revised again"}}
    recorder.record("package_revise", nested, case="nested")
    flattened = {
        "match__id": dataset["id"],
        f"update__resources__{first[:8]}__description": "Changed by its id",
        "update__resources__extend": [{"name": "third", "url": "https://example.org/third.csv"}],
        "include": ["+package__id", "+package__resources", "-package__*"],
    }
    recorder.record("package_revise", flattened, case="flattened")
    form = {
        "match__id": dataset["id"],
        "update__resources__-1__upload": Upload("third.csv", b"a,b\n1,2\n", "text/csv"),
    }
    recorder.record("package_revise", form=form, case="upload")
    recorder.record("package_revise", form=form, case="replaced-upload", error=KEEPS_FILES)
    recorder.record("package_revise", {"match": {"id": dataset["id"], "title": "Another title"}}, case="unmatched", error="Validation Error")
    recorder.record("package_resource_reorder", {"id": dataset["id"], "order": [second, first]})
    parent = recorder.must("organization_show", {"id": "seeded-parent-organization"})
    recorder.record("package_owner_org_update", {"id": dataset["id"], "organization_id": parent["id"]})
    # 2.12 saves the new organization but doesn't update the index, which `package_show` and a later patch read.
    recorder.record("package_show", {"id": dataset["id"]}, case="after-owner-org-update")
    recorder.record("package_delete", {"id": identifier})
    recorder.record("package_show", {"id": identifier}, case="deleted")
    recorder.record("dataset_purge", {"id": identifier})


def patching_resources(recorder):
    """What a patch does to the resources of a dataset, with the argument missing and with an empty list."""
    dataset = recorder.must("package_create", draft(recorder, "patched"))
    recorder.record("package_patch", {"id": dataset["id"], "title": "Kept"}, case="without-resources")
    recorder.record("package_patch", {"id": dataset["id"], "resources": []}, case="no-resources")


def updating_without_lists(recorder):
    """What an update does to a dataset's groups, tags and extras when it doesn't name them."""
    dataset = recorder.must("package_create", draft(recorder, "listless"))
    alone = {"id": dataset["id"], "name": dataset["name"], "owner_org": "seeded-organization", "resources": []}
    recorder.record("package_update", alone, case="without-groups")


def times_of_change(recorder):
    """Who may say when a dataset was changed. Releases before 2.12 ignore the argument, and 2.12 takes it from a sysadmin."""
    for user, case in ((ADMIN, "metadata-modified"), ("org-editor", "metadata-modified-by-editor")):
        dataset = {"name": recorder.name(case), "owner_org": "seeded-organization", "metadata_modified": "2020-01-01T00:00:00"}
        created = recorder.record("package_create", dataset, case=case, user=user)
        updated = {**created, "title": "Updated", "metadata_modified": "2020-01-02T00:00:00"}
        recorder.record("package_update", updated, case=case, user=user)
        patched = {"id": created["id"], "title": "Patched", "metadata_modified": "2020-01-03T00:00:00"}
        recorder.record("package_patch", patched, case=case, user=user)
        revised = {"match": {"id": created["id"]}, "update": {"title": "Revised", "metadata_modified": "2020-01-04T00:00:00"}}
        recorder.record("package_revise", revised, case=case, user=user)


def chosen_ids(recorder):
    """Ids that a caller sets: a dataset's, which has to be a UUID from 2.11, and an extra's."""
    dataset = {"owner_org": "seeded-organization"}
    recorder.record("package_create", {**dataset, "name": recorder.name("chosen-id"), "id": str(uuid.uuid4())}, case="id")
    refused = {"2.11": "Validation Error", "2.12": "Validation Error"}
    name = recorder.name("chosen-id-no-uuid")
    recorder.record("package_create", {**dataset, "name": name, "id": name}, case="id-no-uuid", error=refused)
    recorder.record("package_create", {**dataset, "name": recorder.name("id-by-editor"), "id": str(uuid.uuid4())}, case="id-by-editor", user="org-editor", error="Validation Error")
    for user, case, error in ((ADMIN, "extra-id", None), ("org-editor", "extra-id-by-editor", {"2.12": "Validation Error"})):
        extras = [{"id": str(uuid.uuid4()), "key": "frequency", "value": "daily"}]
        recorder.record("package_create", {**dataset, "name": recorder.name(case), "extras": extras}, case=case, user=user, error=error)


def bulk(recorder):
    organization = recorder.must("organization_show", {"id": "seeded-organization"})["id"]
    identifiers = [recorder.must("package_create", {"name": recorder.name(f"bulk-{n}"), "owner_org": organization})["id"] for n in (1, 2)]
    for change in ("private", "public", "delete"):
        recorder.record(f"bulk_update_{change}", {"org_id": organization, "datasets": identifiers})
        recorder.record("package_show", {"id": identifiers[0]}, case=f"after-bulk-update-{change}")


def relationships(recorder):
    recorder.record("package_relationships_list", {"id": "seeded-dataset"})
    narrowed = {"id": "seeded-dataset", "id2": "seeded-related-dataset", "rel": "depends_on"}
    recorder.record("package_relationships_list", narrowed, case="narrowed")
    recorder.record("package_relationships_list", {"id": "seeded-dataset", "rel": "child_of"}, case="none", error="Not Found Error")
    pair = {"subject": recorder.name("smallest"), "object": "seeded-dataset", "type": "derives_from"}
    recorder.record("package_relationship_create", {**pair, "comment": "Recorded"})
    recorder.record("package_relationship_update", {**pair, "comment": "Recorded"})
    # CKAN saves a changed comment, then fails to describe the relationship it saved.
    recorder.record("package_relationship_update", {**pair, "comment": "Changed"}, case="changed-comment", error="Internal Server Error")
    recorder.record("package_relationships_list", {"id": pair["subject"]}, case="after-changed-comment")
    recorder.record("package_relationship_delete", pair)


def lost_relationships(recorder):
    """What happens to a relationship when its dataset is shown, changed or created with it."""
    subject = recorder.must("package_create", {"name": recorder.name("subject"), "owner_org": "seeded-organization"})["id"]
    recorder.must("package_relationship_create", {"subject": subject, "object": "seeded-dataset", "type": "links_to", "comment": "Recorded"})
    # Creating a relationship doesn't update the search index, and `package_show` answers from the index.
    recorder.record("package_show", {"id": subject}, case="after-relationship")
    # A patch starts from that answer. No relationship is listed there, so the patch removes the one there is.
    recorder.must("package_patch", {"id": subject, "notes": "Changed"})
    recorder.record("package_relationships_list", {"id": subject}, case="after-patch")
    # A patch of the other dataset and a new resource do the same. Each step has a type of its own, because of what
    # follows.
    other = recorder.name("patched")

    def relate(kind):
        recorder.must("package_relationship_create", {"subject": subject, "object": other, "type": kind})

    relate("depends_on")
    recorder.must("package_patch", {"id": other, "notes": "Changed"})
    recorder.record("package_relationships_list", {"id": subject}, case="after-patch-of-object")
    relate("derives_from")
    recorder.must("resource_create", {"package_id": subject, "url": "https://example.org/added.csv"})
    recorder.record("package_relationships_list", {"id": subject}, case="after-resource-create")
    # CKAN brings back a relationship that was removed, then fails to describe it.
    again = {"subject": subject, "object": other, "type": "derives_from"}
    recorder.record("package_relationship_create", again, case="again", error="Internal Server Error")
    # An update doesn't start from the index. It keeps the relationship and brings it into the index, and that's where
    # 2.12 fails.
    updated = {"id": subject, "name": recorder.name("subject"), "title": "Updated", "owner_org": "seeded-organization", "resources": []}
    recorder.record("package_update", updated, case="related", error={"2.12": "Internal Server Error"})
    recorder.record("package_relationships_list", {"id": subject}, case="after-update")
    recorder.record("package_show", {"id": subject}, case="after-update-of-related")
    related = {"name": recorder.name("related"), "owner_org": "seeded-organization", "relationships_as_subject": [{"object": "seeded-dataset", "type": "links_to"}]}
    # 2.12 fails to index the dataset, and saves nothing.
    recorder.record("package_create", related, case="relationships", error={"2.12": "Internal Server Error"})
    recorder.record("package_show", {"id": related["name"]}, case="relationships", error={"2.12": "Not Found Error"})


def run(recorder):
    reads(recorder)
    writes(recorder)
    patching_resources(recorder)
    updating_without_lists(recorder)
    times_of_change(recorder)
    chosen_ids(recorder)
    bulk(recorder)
    relationships(recorder)
    lost_relationships(recorder)
