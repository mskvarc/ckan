"""Tags, vocabularies and term translations."""


def tags(recorder):
    recorder.record("tag_list", {"query": "seeded"})
    recorder.record("tag_list", {"vocabulary_id": "seeded-vocabulary", "all_fields": True}, case="full")
    recorder.record("tag_search", {"query": "seeded", "limit": 5, "offset": 0})
    recorder.record("tag_search", {"query": "alp", "vocabulary_id": "seeded-vocabulary"}, case="vocabulary")
    recorder.record("tag_autocomplete", {"query": "see", "limit": 5, "offset": 0})
    recorder.record("tag_show", {"id": "seeded", "include_datasets": True})
    recorder.record("tag_show", {"id": "alpha", "vocabulary_id": "seeded-vocabulary"}, case="vocabulary")
    recorder.record("tag_search", {"query": ["SEED", "ded"]}, case="several-texts")
    recorder.record("tag_search", {"query": []}, case="no-text")
    # CKAN only tells you that there's no such vocabulary when you don't say what to look for.
    unknown = {"vocabulary_id": "no-such-vocabulary"}
    recorder.record("tag_list", unknown, case="unknown-vocabulary", error="Not Found Error")
    recorder.record("tag_list", {**unknown, "query": "seeded"}, case="unknown-vocabulary-with-query")
    recorder.record("tag_search", {**unknown, "query": "seeded"}, case="unknown-vocabulary")
    recorder.record("tag_autocomplete", {**unknown, "query": "seeded"}, case="unknown-vocabulary")
    unused = recorder.name("unused")
    dataset = recorder.must("package_create", {"name": unused, "owner_org": "seeded-organization", "tags": [{"name": unused}]})
    recorder.must("package_patch", {"id": dataset["id"], "tags": []})
    # No dataset has the tag any more.
    recorder.record("tag_search", {"query": unused}, case="unused")
    recorder.record("tag_list", case="all")
    recorder.must("dataset_purge", {"id": dataset["id"]})


def vocabularies(recorder):
    recorder.record("vocabulary_list")
    recorder.record("vocabulary_show", {"id": "seeded-vocabulary"})
    created = recorder.record("vocabulary_create", {"name": recorder.name("vocabulary"), "tags": [{"name": "one"}, {"name": "two"}]})
    tag = recorder.record("tag_create", {"name": "three", "vocabulary_id": created["id"]})
    recorder.record("tag_delete", {"id": tag["id"], "vocabulary_id": created["id"]})
    recorder.record("vocabulary_update", {"id": created["id"], "name": recorder.name("vocabulary-renamed"), "tags": [{"name": "one"}]})
    # A vocabulary that still has tags can't be deleted, and CKAN doesn't tell you so.
    recorder.record("vocabulary_delete", {"id": created["id"]}, case="with-tags", error="Internal Server Error")
    recorder.record("vocabulary_update", {"id": created["id"], "tags": []}, case="no-tags")
    recorder.record("vocabulary_delete", {"id": created["id"]})
    recorder.record("vocabulary_create", {"name": recorder.name("vocabulary-without-tags")}, case="without-tags")
    recorder.must("vocabulary_delete", {"id": recorder.name("vocabulary-without-tags")})
    repeated = {"name": recorder.name("vocabulary-repeated"), "tags": [{"name": "one"}, {"name": "one"}]}
    recorder.record("vocabulary_create", repeated, case="repeated-tag", error="Internal Server Error")


def tag_of_a_dataset(recorder):
    """What a dataset shows of a tag that its vocabulary has lost, and what the next patch does with it."""
    vocabulary = recorder.must("vocabulary_create", {"name": recorder.name("vocabulary-in-use"), "tags": [{"name": "one"}]})
    tag = {"name": "one", "vocabulary_id": vocabulary["id"]}
    dataset = recorder.must("package_create", {"name": recorder.name("tagged"), "owner_org": "seeded-organization", "tags": [tag]})
    recorder.must("vocabulary_update", {"id": vocabulary["id"], "tags": []})
    recorder.record("package_show", {"id": dataset["id"]}, case="after-vocabulary-update")
    recorder.must("package_patch", {"id": dataset["id"], "notes": "Patched."})
    recorder.record("vocabulary_show", {"id": vocabulary["id"]}, case="after-patch-of-tagged")
    recorder.must("vocabulary_update", {"id": vocabulary["id"], "tags": [{"name": "one"}]})
    recorder.must("package_patch", {"id": dataset["id"], "tags": [tag]})
    recorder.must("tag_delete", {"id": "one", "vocabulary_id": vocabulary["id"]})
    recorder.record("package_show", {"id": dataset["id"]}, case="after-tag-delete")
    recorder.must("package_patch", {"id": dataset["id"], "notes": "Patched again."})
    recorder.record("vocabulary_show", {"id": vocabulary["id"]}, case="after-tag-delete")
    recorder.must("dataset_purge", {"id": dataset["id"]})
    recorder.must("vocabulary_delete", {"id": vocabulary["id"]})


def translations(recorder):
    recorder.record("term_translation_update", {"term": "water", "term_translation": "Wasser", "lang_code": "de"})
    several = [{"term": "water", "term_translation": "eau", "lang_code": "fr"}, {"term": "air", "term_translation": "Luft", "lang_code": "de"}]
    recorder.record("term_translation_update_many", {"data": several})
    recorder.record("term_translation_show", {"terms": ["water", "air"], "lang_codes": ["de"]})
    # An empty list of terms means all of them, but an empty list of languages means none.
    recorder.record("term_translation_show", {"terms": []}, case="every-term")
    recorder.record("term_translation_show", {"terms": [""]}, case="empty-term")
    recorder.record("term_translation_show", {"terms": ["water"], "lang_codes": []}, case="no-language")
    refused = [{"term": "earth", "term_translation": "Erde", "lang_code": "de"}, {"term": "fire", "term_translation": "", "lang_code": "de"}]
    recorder.record("term_translation_update_many", {"data": refused}, case="refused", error="Validation Error")
    recorder.record("term_translation_show", {"terms": ["earth", "fire"]}, case="after-refused")


def run(recorder):
    tags(recorder)
    vocabularies(recorder)
    tag_of_a_dataset(recorder)
    translations(recorder)
