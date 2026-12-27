//! Tags and vocabularies, and translations of terms, on every test site.

use crate::site::{admin, find_in_index, sites, unused_name};
use ckan::{
    client::{Client, ReqwestTransport},
    http::ActionErrorKind,
    model::{Dataset, DatasetChanges, DatasetDraft, Tag, TagDraft, TermTranslationDraft, Visibility},
};

/// Creates a public dataset with some tags.
async fn tagged(client: &Client<ReqwestTransport>, tags: impl IntoIterator<Item = TagDraft>) -> Dataset {
    let draft = DatasetDraft::builder()
        .name(unused_name("tagged"))
        .owner_org("seeded-organization")
        .tags(tags)
        .build();
    client.datasets().create(&draft.unwrap()).send().await.unwrap()
}

/// The names of the tags a dataset has now.
async fn tags_of(client: &Client<ReqwestTransport>, dataset: &Dataset) -> Vec<String> {
    let shown = client.datasets().show(&dataset.id).send().await.unwrap();
    names(&shown.tags)
}

fn names(tags: &[Tag]) -> Vec<String> {
    tags.iter().map(|tag| tag.name.to_string()).collect()
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_free_tag_is_found_by_every_call_while_a_dataset_has_it() {
    for site in sites() {
        let client = admin(&site).await;
        let name = unused_name("found");
        let dataset = tagged(&client, [TagDraft::from(&*name)]).await;
        // An anonymous client finds it too.
        let everyone = site.anonymous();
        let tags = everyone.tags();
        let upper = name.to_uppercase();

        assert_eq!(tags.list().query(&*upper).send().await.unwrap()[0].as_str(), name);
        assert!(tags.list().send().await.unwrap().iter().any(|tag| tag.as_str() == name));
        let listed = tags.list_all_fields().query(&*name).send().await.unwrap().remove(0);
        assert_eq!((listed.display_name.as_deref(), &listed.vocabulary_id), (Some(&*name), &None));
        assert!(tags.list_all_fields().send().await.unwrap().iter().any(|tag| tag.id == listed.id));
        let (start, end) = name.split_at(name.len() / 2);
        let found = tags.search([end, start]).limit(5).offset(0).send().await.unwrap();
        assert_eq!((found.count, &found.results[0].id), (1, &listed.id));
        assert_eq!(tags.search([&*name]).offset(1).send().await.unwrap().results, []);
        assert_eq!(tags.search([&*name, "no such text"]).send().await.unwrap().count, 0);
        assert_eq!(tags.autocomplete(end).limit(5).send().await.unwrap()[0].as_str(), name);
        assert_eq!(tags.autocomplete(end).offset(1).send().await.unwrap(), []);

        for tag in [name.as_str(), listed.id.as_str()] {
            assert_eq!(tags.show(tag).send().await.unwrap().packages, None);
            let shown = tags.show(tag).include_datasets().send().await.unwrap();
            assert_eq!(shown.packages.unwrap()[0].id, dataset.id);
        }
        // CKAN leaves out a private dataset, even for a sysadmin, but still lists its tags for everyone.
        let private = DatasetChanges::builder().visibility(Visibility::Private).build().unwrap();
        client.datasets().patch(&dataset.id, &private).send().await.unwrap();
        let shown = client.tags().show(&*name).include_datasets().send().await.unwrap();
        assert_eq!(shown.packages, Some(Vec::new()));
        assert!(tags.list().send().await.unwrap().iter().any(|tag| tag.as_str() == name));

        client.datasets().purge(&dataset.id).send().await.unwrap();
        assert!(!tags.list().send().await.unwrap().iter().any(|tag| tag.as_str() == name));
        // The tag itself is still there.
        assert_eq!(tags.show(&*name).send().await.unwrap().id, listed.id);
        client.tags().delete(&listed.id).send().await.unwrap();
        assert_eq!(tags.show(&*name).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_name_alone_is_that_of_a_free_tag() {
    for site in sites() {
        let client = admin(&site).await;
        let (tags, vocabularies) = (client.tags(), client.vocabularies());
        let name = unused_name("namesake");
        let vocabulary = vocabularies.create(&*name).tags([&*name]).send().await.unwrap();
        // The vocabulary's tag is there, but its name alone doesn't find it.
        assert_eq!(tags.show(&*name).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
        assert_eq!(tags.delete(&*name).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));

        let of_vocabulary = TagDraft::from(&*name).of_vocabulary(&vocabulary.id);
        let dataset = tagged(&client, [TagDraft::from(&*name), of_vocabulary]).await;
        assert_eq!(dataset.tags.len(), 2);
        tags.delete(&*name).send().await.unwrap();
        let kept = client.datasets().show(&dataset.id).send().await.unwrap().tags;
        assert_eq!(kept.iter().map(|tag| &tag.vocabulary_id).collect::<Vec<_>>(), [&Some(vocabulary.id.clone())]);

        tags.delete(&*name).vocabulary_id(&*name).send().await.unwrap();
        assert_eq!(tags_of(&client, &dataset).await, [] as [&str; 0]);
        vocabularies.delete(&vocabulary.id).send().await.unwrap();
        client.datasets().purge(&dataset.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_vocabulary_is_created_changed_and_deleted() {
    for site in sites() {
        let client = admin(&site).await;
        let (tags, vocabularies) = (client.tags(), client.vocabularies());
        let name = unused_name("vocabulary");
        let created = vocabularies.create(&*name).tags(["jazz", "soul"]).send().await.unwrap();
        assert_eq!((created.name.as_str(), created.tags.len()), (&*name, 2));
        assert!(vocabularies.list().send().await.unwrap().iter().any(|listed| listed.id == created.id));
        let taken = vocabularies.create(&*name).send().await.unwrap_err();
        assert!(matches!(taken.kind(), Some(ActionErrorKind::Validation(_))));

        // CKAN takes a new tag's vocabulary only by its id.
        assert!(tags.create("funk", &*name).send().await.is_err());
        let funk = tags.create("funk", &created.id).send().await.unwrap();
        assert_eq!(funk.vocabulary_id.as_ref(), Some(&created.id));
        let mut listed = names(&tags.list_all_fields().vocabulary_id(&*name).send().await.unwrap());
        listed.sort();
        assert_eq!(listed, ["funk", "jazz", "soul"]);
        assert_eq!(tags.list().vocabulary_id(&*name).query("FUN").send().await.unwrap()[0].as_str(), "funk");
        assert_eq!(tags.search(["ja"]).vocabulary_id(&*name).send().await.unwrap().results[0].name.as_str(), "jazz");
        assert_eq!(tags.autocomplete("so").vocabulary_id(&*name).send().await.unwrap()[0].as_str(), "soul");
        assert_eq!(tags.show("funk").vocabulary_id(&*name).send().await.unwrap().id, funk.id);
        assert_eq!(tags.show(&funk.id).send().await.unwrap().id, funk.id);

        // An update keeps whatever it doesn't name, but a list of tags replaces the ones that are there.
        let renamed = format!("{name}-renamed");
        let updated = vocabularies.update(&*name).name(&*renamed).send().await.unwrap();
        assert_eq!((updated.name.as_str(), updated.tags.len()), (&*renamed, 3));
        let updated = vocabularies.update(&created.id).tags(["funk", "blues"]).send().await.unwrap();
        let mut left = names(&updated.tags);
        left.sort();
        assert_eq!((updated.name.as_str(), left), (&*renamed, vec!["blues".to_owned(), "funk".to_owned()]));

        // CKAN doesn't say why it won't delete a vocabulary that has tags.
        let refused = vocabularies.delete(&*renamed).send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Internal));
        for tag in vocabularies.show(&*renamed).send().await.unwrap().tags {
            tags.delete(tag.id).send().await.unwrap();
        }
        vocabularies.delete(&*renamed).send().await.unwrap();
        assert_eq!(
            vocabularies.show(&created.id).send().await.unwrap_err().kind(),
            Some(&ActionErrorKind::NotFound)
        );
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dataset_loses_a_deleted_tag_and_on_2_12_not_one_that_an_update_took_out() {
    for site in sites() {
        let client = admin(&site).await;
        let vocabularies = client.vocabularies();
        let vocabulary = vocabularies.create(unused_name("in-use")).tags(["jazz", "soul"]).send().await.unwrap();
        let of_vocabulary = |name: &str| TagDraft::from(name).of_vocabulary(&vocabulary.id);
        let dataset = tagged(&client, [of_vocabulary("jazz"), of_vocabulary("soul")]).await;
        let kept = async || names(&vocabularies.show(&vocabulary.id).send().await.unwrap().tags);
        // 2.12 saves nothing when a patch changes nothing.
        let patched = async |notes: &str| {
            let changes = DatasetChanges::builder().notes(notes).build().unwrap();
            client.datasets().patch(&dataset.id, &changes).send().await.unwrap();
        };

        client.tags().delete("soul").vocabulary_id(&vocabulary.id).send().await.unwrap();
        patched("Once.").await;
        assert_eq!((tags_of(&client, &dataset).await, kept().await), (owned(&["jazz"]), owned(&["jazz"])));

        find_in_index(&client, dataset.id.as_str()).await;
        let none: [&str; 0] = [];
        vocabularies.update(&vocabulary.id).tags(none).send().await.unwrap();
        assert_eq!(kept().await, none);
        patched("Twice.").await;
        // On 2.12.2 the search index still has the tag, and that's where a patch starts from.
        let expected: &[&str] = if site.release.name == "2.12" { &["jazz"] } else { &[] };
        assert_eq!((tags_of(&client, &dataset).await, kept().await), (owned(expected), owned(expected)));

        client.datasets().purge(&dataset.id).send().await.unwrap();
        for tag in vocabularies.show(&vocabulary.id).send().await.unwrap().tags {
            client.tags().delete(tag.id).send().await.unwrap();
        }
        vocabularies.delete(vocabulary.id).send().await.unwrap();
    }
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_datasets_of_a_tag_are_found_only_when_its_vocabulary_has_a_plain_name() {
    for site in sites() {
        let client = admin(&site).await;
        let plain = unused_name("plain");
        for (name, is_found) in [
            (plain.clone(), Some(true)),
            (format!("odd {plain}"), Some(false)),
            (format!("odd:{plain}"), None),
        ] {
            let vocabulary = client.vocabularies().create(&*name).tags(["jazz"]).send().await.unwrap();
            let dataset = tagged(&client, [TagDraft::from("jazz").of_vocabulary(&vocabulary.id)]).await;
            let shown = client.tags().show("jazz").vocabulary_id(&*name).include_datasets().send().await;
            match is_found {
                Some(is_found) => assert_eq!(shown.unwrap().packages.unwrap().len(), usize::from(is_found), "{name}"),
                None => assert_eq!(shown.unwrap_err().kind(), Some(&ActionErrorKind::Search), "{name}"),
            }
            client.datasets().purge(&dataset.id).send().await.unwrap();
            client.tags().delete("jazz").vocabulary_id(&vocabulary.id).send().await.unwrap();
            client.vocabularies().delete(&vocabulary.id).send().await.unwrap();
        }
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_term_is_translated_one_by_one_and_together() {
    fn into_german(term: &str, translation: &str) -> TermTranslationDraft {
        TermTranslationDraft::builder().term(term).lang_code("de").term_translation(translation).build()
    }
    for site in sites() {
        let client = admin(&site).await;
        let translations = client.translations();
        let (water, air) = (unused_name("water"), unused_name("air"));
        let written = translations.update(&into_german(&water, "Waser")).send().await.unwrap();
        assert_eq!((written.term, written.term_translation.as_str()), (water.clone(), "Waser"));
        let french = TermTranslationDraft::builder().term(&*water).lang_code("fr").term_translation("eau").build();
        translations
            .update_many([into_german(&water, "Wasser"), into_german(&air, "Luft"), french])
            .send()
            .await
            .unwrap();

        // Anyone can read them.
        let everyone = site.anonymous();
        let translations = everyone.translations();
        let shown = async |terms: &[&str], languages: &[&str]| {
            let shown = translations.show(terms.iter().copied()).lang_codes(languages.iter().copied());
            let mut texts: Vec<_> = shown.send().await.unwrap().into_iter().map(|found| found.term_translation).collect();
            texts.sort();
            texts
        };
        assert_eq!(shown(&[&water, &air], &["de", "fr"]).await, ["Luft", "Wasser", "eau"]);
        assert_eq!(shown(&[&water], &["fr"]).await, ["eau"]);
        assert_eq!(translations.show([&*water]).send().await.unwrap().len(), 2);
        let none: [&str; 0] = [];
        assert_eq!(translations.show(none).send().await.unwrap(), []);
        let all = translations.show_all().send().await.unwrap();
        assert!([&water, &air].iter().all(|term| all.iter().any(|found| found.term == **term)));
        let german = translations.show_all().lang_codes(["de"]).send().await.unwrap();
        assert!(german.len() < all.len() && german.iter().all(|found| found.lang_code.as_str() == "de"));

        // If one is refused, none of them is written. CKAN also refuses an empty list.
        let (earth, fire) = (unused_name("earth"), unused_name("fire"));
        let refused = client
            .translations()
            .update_many([into_german(&earth, "Erde"), into_german(&fire, "")])
            .send()
            .await;
        assert!(matches!(refused.unwrap_err().kind(), Some(ActionErrorKind::Validation(_))));
        assert_eq!(translations.show([&*earth]).send().await.unwrap(), []);
        let nothing: [TermTranslationDraft; 0] = [];
        assert!(client.translations().update_many(nothing).send().await.is_err());
    }
}
