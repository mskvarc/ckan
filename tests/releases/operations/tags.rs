//! Operations on tags and vocabularies, and on translations of terms.

use crate::{
    recorded::Exchange,
    replay::{assert_request, assert_whole, exchanges, read, replayed, sent},
};
use ckan::{
    http::{
        ActionErrorKind,
        ApiEndpoint,
        RequestError,
        ResponseError,
        operation::{
            Operation,
            PackageShow,
            TagAutocomplete,
            TagCreate,
            TagDelete,
            TagList,
            TagListAllFields,
            TagSearch,
            TagShow,
            TermTranslationShow,
            TermTranslationShowAll,
            TermTranslationUpdate,
            TermTranslationUpdateMany,
            VocabularyCreate,
            VocabularyDelete,
            VocabularyList,
            VocabularyShow,
            VocabularyUpdate,
        },
    },
    model::{Tag, TermTranslationDraft},
};
use std::fmt::Debug;

/// The names of tags.
fn names(tags: &[Tag]) -> Vec<&str> {
    tags.iter().map(|tag| tag.name.as_str()).collect()
}

/// The kind of error in an exchange whose request is the one the operation writes.
fn refused<O: Operation<Output: Debug>>(operation: &O, exchange: &Exchange) -> ActionErrorKind {
    assert_request(operation, exchange);
    match read(operation, exchange) {
        Err(ResponseError::Action { error, .. }) => error.kind,
        other => panic!("{}: {other:?}", exchange.release),
    }
}

#[test]
fn tag_list_returns_names_or_tags_with_their_fields() {
    for exchange in exchanges("tag_list") {
        let tags = replayed(&TagList::builder().query("seeded").build(), &exchange);
        assert_whole(&tags, exchange.response.success());
        assert_eq!(tags[0].as_str(), "seeded");
    }
    for exchange in exchanges("tag_list.full") {
        let tags = replayed(&TagListAllFields::builder().vocabulary_id("seeded-vocabulary").build(), &exchange);
        assert_whole(&tags, exchange.response.success());
        assert!(
            tags.iter()
                .all(|tag| tag.vocabulary_id.is_some() && tag.display_name.is_some() && tag.other.is_empty())
        );
    }
}

#[test]
fn only_a_search_finds_a_tag_that_no_dataset_has() {
    for (all, unused) in exchanges("tag_list.all").into_iter().zip(exchanges("tag_search.unused")) {
        let name = sent(&unused, "/body/query");
        assert!(replayed(&TagList::builder().build(), &all).iter().all(|tag| tag.as_str() != name));
        // The recorder sends a single text, and the crate sends a list of one.
        let found = read(&TagSearch::builder([name]).build(), &unused).unwrap().result;
        assert_eq!((found.count, names(&found.results)), (1, vec![name]));
    }
}

#[test]
fn tag_search_finds_the_tags_with_every_text() {
    for exchange in exchanges("tag_search.several-texts") {
        let found = replayed(&TagSearch::builder(["SEED", "ded"]).build(), &exchange);
        assert_whole(&found, exchange.response.success());
        assert_eq!((found.count, names(&found.results)), (1, vec!["seeded"]));
        assert_eq!((&found.results[0].display_name, &found.results[0].vocabulary_id), (&None, &None));
    }
    for exchange in exchanges("tag_search.no-text") {
        let none: [&str; 0] = [];
        assert_eq!(replayed(&TagSearch::builder(none).build(), &exchange).count, 0);
    }
    for exchange in exchanges("tag_search").into_iter().chain(exchanges("tag_search.vocabulary")) {
        let found = read(&TagSearch::builder(["a"]).build(), &exchange).unwrap().result;
        assert_whole(&found, exchange.response.success());
        assert_eq!(found.results.len(), 1);
    }
}

#[test]
fn a_vocabulary_that_is_not_there_is_an_error_only_for_a_list_without_a_text() {
    let list = || TagList::builder().vocabulary_id("no-such-vocabulary");
    for exchange in exchanges("tag_list.unknown-vocabulary") {
        assert_eq!(refused(&list().build(), &exchange), ActionErrorKind::NotFound);
    }
    for exchange in exchanges("tag_list.unknown-vocabulary-with-query") {
        assert_eq!(replayed(&list().query("seeded").build(), &exchange), []);
    }
    for exchange in exchanges("tag_search.unknown-vocabulary") {
        assert_eq!(read(&TagSearch::builder(["seeded"]).build(), &exchange).unwrap().result.count, 0);
    }
    for exchange in exchanges("tag_autocomplete.unknown-vocabulary") {
        let autocomplete = TagAutocomplete::builder("seeded").vocabulary_id("no-such-vocabulary").build();
        assert_eq!(replayed(&autocomplete, &exchange), []);
    }
}

#[test]
fn tag_autocomplete_returns_names() {
    for exchange in exchanges("tag_autocomplete") {
        let tags = replayed(&TagAutocomplete::builder("see").limit(5).offset(0).build(), &exchange);
        assert_whole(&tags, exchange.response.success());
        assert_eq!(tags[0].as_str(), "seeded");
    }
}

#[test]
fn tag_show_returns_the_datasets_on_request() {
    for exchange in exchanges("tag_show") {
        let tag = replayed(&TagShow::builder("seeded").include_datasets().build(), &exchange);
        let datasets = tag.packages.unwrap();
        assert_eq!(datasets.len(), exchange.response.success()["packages"].as_array().unwrap().len());
        let seeded = datasets.iter().find(|dataset| dataset.name.as_str() == "seeded-dataset").unwrap();
        assert_eq!(seeded.resources.len(), 3, "{}", exchange.release);
        assert!(names(&seeded.tags).contains(&"seeded"));
    }
    for exchange in exchanges("tag_show.vocabulary") {
        let tag = replayed(&TagShow::builder("alpha").vocabulary_id("seeded-vocabulary").build(), &exchange);
        assert_whole(&tag, exchange.response.success());
        assert_eq!(tag.packages, None);
    }
}

#[test]
fn a_tag_is_added_to_a_vocabulary_and_deleted() {
    for exchange in exchanges("tag_create") {
        let vocabulary = sent(&exchange, "/body/vocabulary_id");
        let tag = replayed(&TagCreate::builder("three", vocabulary).build(), &exchange);
        assert_whole(&tag, exchange.response.success());
        assert_eq!((tag.vocabulary_id.unwrap().as_str(), tag.packages), (vocabulary, Some(Vec::new())));
    }
    for exchange in exchanges("tag_delete") {
        let delete = TagDelete::builder(sent(&exchange, "/body/id")).vocabulary_id(sent(&exchange, "/body/vocabulary_id"));
        replayed(&delete.build(), &exchange);
    }
}

#[test]
fn a_vocabulary_is_created_shown_and_changed() {
    for exchange in exchanges("vocabulary_create") {
        let create = VocabularyCreate::builder("recorded-vocabulary").tags(["one", "two"]).build();
        let vocabulary = replayed(&create, &exchange);
        assert_whole(&vocabulary, exchange.response.success());
        assert_eq!(names(&vocabulary.tags), ["one", "two"]);
    }
    for exchange in exchanges("vocabulary_create.without-tags") {
        let create = VocabularyCreate::builder("recorded-vocabulary-without-tags").build();
        assert_eq!(replayed(&create, &exchange).tags, []);
    }
    for exchange in exchanges("vocabulary_show") {
        let vocabulary = replayed(&VocabularyShow::builder("seeded-vocabulary").build(), &exchange);
        assert_whole(&vocabulary, exchange.response.success());
    }
    for exchange in exchanges("vocabulary_list") {
        let vocabularies = replayed(&VocabularyList::builder().build(), &exchange);
        assert_whole(&vocabularies, exchange.response.success());
        assert_eq!(vocabularies[0].name.as_str(), "seeded-vocabulary");
    }
    for exchange in exchanges("vocabulary_update") {
        let update = VocabularyUpdate::builder(sent(&exchange, "/body/id"))
            .name("recorded-vocabulary-renamed")
            .tags(["one"]);
        let vocabulary = replayed(&update.build(), &exchange);
        assert_whole(&vocabulary, exchange.response.success());
        assert_eq!(names(&vocabulary.tags), ["one"]);
    }
    for exchange in exchanges("vocabulary_update.no-tags") {
        let none: [&str; 0] = [];
        let update = VocabularyUpdate::builder(sent(&exchange, "/body/id")).tags(none);
        assert_eq!(replayed(&update.build(), &exchange).tags, []);
    }
}

#[test]
fn ckan_fails_for_a_tag_that_is_there_twice_and_for_a_vocabulary_that_has_tags() {
    for exchange in exchanges("vocabulary_create.repeated-tag") {
        let create = VocabularyCreate::builder("recorded-vocabulary-repeated").tags(["one", "one"]).build();
        assert_eq!(refused(&create, &exchange), ActionErrorKind::Internal);
    }
    for exchange in exchanges("vocabulary_delete") {
        replayed(&VocabularyDelete::builder(sent(&exchange, "/body/id")).build(), &exchange);
    }
    for exchange in exchanges("vocabulary_delete.with-tags") {
        let delete = VocabularyDelete::builder(sent(&exchange, "/body/id")).build();
        assert_eq!(refused(&delete, &exchange), ActionErrorKind::Internal);
    }
}

#[test]
fn a_tag_that_an_update_took_out_of_its_vocabulary_comes_back_on_2_12_and_a_deleted_one_does_not() {
    let shown = |name: &str| {
        let datasets = exchanges(name).into_iter().map(|exchange| {
            let show = PackageShow::builder(sent(&exchange, "/body/id")).build();
            replayed(&show, &exchange).tags.len()
        });
        datasets.collect::<Vec<_>>()
    };
    let kept = |name: &str| {
        let vocabularies = exchanges(name).into_iter().map(|exchange| {
            let show = VocabularyShow::builder(sent(&exchange, "/body/id")).build();
            replayed(&show, &exchange).tags.len()
        });
        vocabularies.collect::<Vec<_>>()
    };
    assert_eq!(shown("package_show.after-vocabulary-update"), [0, 0, 1]);
    assert_eq!(kept("vocabulary_show.after-patch-of-tagged"), [0, 0, 1]);
    assert_eq!(shown("package_show.after-tag-delete"), [0, 0, 0]);
    assert_eq!(kept("vocabulary_show.after-tag-delete"), [0, 0, 0]);
}

#[test]
fn a_name_that_is_none_is_not_sent() {
    let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).build().unwrap();
    let requests = [
        endpoint.request(&TagCreate::builder("a,b", "c").build()),
        endpoint.request(&VocabularyCreate::builder("g").build()),
        endpoint.request(&VocabularyCreate::builder("genres").tags(["jazz", "r&b"]).build()),
        endpoint.request(&VocabularyUpdate::builder("genres").tags(["r&b"]).build()),
    ];
    assert!(requests.iter().all(|request| matches!(request, Err(RequestError::Arguments(_)))));
}

fn translation(term: &str, lang_code: &str, term_translation: &str) -> TermTranslationDraft {
    TermTranslationDraft::builder()
        .term(term)
        .lang_code(lang_code)
        .term_translation(term_translation)
        .build()
}

#[test]
fn a_translation_is_written_and_shown() {
    for exchange in exchanges("term_translation_update") {
        let translated = replayed(&TermTranslationUpdate::builder(&translation("water", "de", "Wasser")).build(), &exchange);
        assert_whole(&translated, exchange.response.success());
        assert_eq!(translated.lang_code.as_str(), "de");
    }
    for exchange in exchanges("term_translation_update_many") {
        let several = [translation("water", "fr", "eau"), translation("air", "de", "Luft")];
        replayed(&TermTranslationUpdateMany::builder(several).build(), &exchange);
    }
    for exchange in exchanges("term_translation_show") {
        let shown = replayed(&TermTranslationShow::builder(["water", "air"]).lang_codes(["de"]).build(), &exchange);
        assert_whole(&shown, exchange.response.success());
        assert_eq!(shown.len(), 2);
    }
}

#[test]
fn several_translations_are_written_together_or_not_at_all() {
    for exchange in exchanges("term_translation_update_many.refused") {
        let several = [translation("earth", "de", "Erde"), translation("fire", "de", "")];
        let kind = refused(&TermTranslationUpdateMany::builder(several).build(), &exchange);
        assert!(matches!(kind, ActionErrorKind::Validation(_)), "{kind:?}");
    }
    for exchange in exchanges("term_translation_show.after-refused") {
        assert_eq!(replayed(&TermTranslationShow::builder(["earth", "fire"]).build(), &exchange), []);
    }
}

#[test]
fn no_term_finds_nothing_and_every_term_is_a_call_of_its_own() {
    for exchange in exchanges("term_translation_show.every-term") {
        assert_eq!(replayed(&TermTranslationShowAll::builder().build(), &exchange).len(), 3);
    }
    let none: [&str; 0] = [];
    for exchange in exchanges("term_translation_show.empty-term") {
        assert_eq!(replayed(&TermTranslationShow::builder(none).build(), &exchange), []);
    }
    for exchange in exchanges("term_translation_show.no-language") {
        assert_eq!(replayed(&TermTranslationShow::builder(["water"]).lang_codes(none).build(), &exchange), []);
    }
}
