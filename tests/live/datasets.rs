//! Datasets, on every test site.

use crate::site::{AnyAction, admin, find_in_index, sites, unused_name};
use ckan::{
    client::ClientError,
    http::{ActionErrorKind, SiteProfile, Unsupported, Upload},
    model::{Change, Dataset, DatasetChanges, DatasetDraft, FieldPath, OtherFields, RecordId, RecordKey, ResourceDraft, Resources, State, Visibility},
};
use jiff::civil::date;
use serde::Deserialize;
use serde_json::json;
use std::{collections::BTreeSet, slice};

/// The organization of every dataset the tests create.
pub(crate) const ORGANIZATION: &str = "seeded-organization";

/// A dataset draft with a name no other test uses.
pub(crate) fn draft(name: &str, title: &str) -> DatasetDraft {
    DatasetDraft::builder().name(name).title(title).owner_org(ORGANIZATION).build().unwrap()
}

/// A draft that sets every field of a dataset.
fn whole(name: &str) -> DatasetDraft {
    DatasetDraft::builder()
        .name(name)
        .title("Kvalita ovzdušia")
        .notes("Hourly means.")
        .url("https://example.org/air")
        .version("1.0")
        .author("Ada Author")
        .author_email("ada.author@example.org")
        .maintainer("Mika Maintainer")
        .maintainer_email("mika.maintainer@example.org")
        .license_id("cc-by")
        .visibility(Visibility::Private)
        .state(State::Active)
        .dataset_type("dataset")
        .owner_org(ORGANIZATION)
        .tags(["ovzdušie", "air quality"])
        .groups(["seeded-group"])
        .extras([("frequency", "monthly")])
        .plugin_data(OtherFields::default().with("tests", OtherFields::default().with("kept", true)))
        .build()
        .unwrap()
}

/// A resource that is a link.
fn link(name: &str) -> ResourceDraft {
    ResourceDraft::builder().name(name).url(format!("https://example.org/{name}.csv")).build()
}

/// The names of a dataset's resources, in order.
fn resource_names(dataset: &Dataset) -> Vec<&str> {
    dataset.resources.iter().filter_map(|resource| resource.name.as_deref()).collect()
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dataset_is_created_shown_and_purged() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("created");
        let whole = whole(&name);
        let table = ResourceDraft::builder()
            .name("table")
            .url("https://example.org/table.csv")
            .size(1024)
            .last_modified(date(2025, 1, 2).at(3, 4, 5, 60_000_000))
            .other(OtherFields::default().with("columns", 3).with("checked", false))
            .build();
        let created = datasets.create(&whole).resources([table]).send().await.unwrap();
        assert_eq!((created.name.as_str(), created.title.as_deref()), (name.as_str(), Some("Kvalita ovzdušia")));
        assert_eq!(
            (created.visibility, created.license_title.as_deref()),
            (Visibility::Private, Some("Creative Commons Attribution"))
        );
        let tags: BTreeSet<&str> = created.tags.iter().map(|tag| tag.name.as_str()).collect();
        assert_eq!(tags, BTreeSet::from(["ovzdušie", "air quality"]));
        assert_eq!((created.groups[0].name.as_str(), created.extras[0].value.as_str()), ("seeded-group", "monthly"));
        let table = &created.resources[0];
        assert_eq!((table.size, table.last_modified), (Some(1024), Some(date(2025, 1, 2).at(3, 4, 5, 60_000_000))));
        assert_eq!(table.other.names().collect::<BTreeSet<_>>(), BTreeSet::from(["checked", "columns"]));

        let shown = datasets.show(&created.name).include_plugin_data().use_default_schema().send().await.unwrap();
        assert_eq!((&shown.id, shown.metadata_created), (&created.id, created.metadata_created));
        assert_eq!(shown.plugin_data.unwrap().to_string(), r#"{"tests":{"kept":true}}"#);

        // Only members can see a private dataset.
        let refused = site.anonymous().datasets().show(&*name).send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));

        datasets.delete(&*name).send().await.unwrap();
        assert_eq!(datasets.show(&*name).send().await.unwrap().state, Some(State::Deleted));
        datasets.purge(&created.id).send().await.unwrap();
        assert_eq!(datasets.show(&created.id).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_update_with_resources_replaces_them_on_every_release() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("replaced");
        let first = DatasetDraft::builder()
            .name(&*name)
            .owner_org(ORGANIZATION)
            .groups(["seeded-group"])
            .tags(["first"])
            .extras([("frequency", "monthly")])
            .build()
            .unwrap();
        let created = datasets.create(&first).resources([link("a"), link("b")]).send().await.unwrap();
        assert_eq!((created.groups.len(), created.tags.len(), created.extras.len()), (1, 1, 1));

        // The site's resources go back as they are, with one added.
        let kept = created.resources.iter().cloned().map(ResourceDraft::from);
        let second = draft(&name, "Second");
        let updated = datasets.update(&*name, &second).resources(kept.chain([link("c")])).send().await.unwrap();
        assert_eq!((updated.title.as_deref(), resource_names(&updated)), (Some("Second"), vec!["a", "b", "c"]));
        assert_eq!(updated.resources[1].id, created.resources[1].id);
        assert_eq!(updated.resources[1].created, created.resources[1].created);

        let updated = datasets.update(&*name, &second).resources([link("d")]).send().await.unwrap();
        assert_eq!(resource_names(&updated), ["d"]);
        // The draft names no group, tag or extra, so the dataset ends up without any, on every release.
        assert_eq!((updated.groups, updated.tags, updated.extras), (Vec::new(), Vec::new(), Vec::new()));
        datasets.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dataset_that_goes_back_as_a_draft_with_changes_keeps_everything_else() {
    for site in sites() {
        let client = admin(&site).await;
        let (datasets, resources) = (client.datasets(), client.resources());
        let name = unused_name("returned");
        datasets.create(&whole(&name)).resources([link("a")]).send().await.unwrap();
        let file = ResourceDraft::builder().name("file").format("csv").build();
        let file = resources.create(&*name, &file).upload(Upload::new("a.csv", "a,b\n1,2\n")).send().await.unwrap();
        let show = || datasets.show(&*name).include_plugin_data().send();
        let before = show().await.unwrap();

        let changes = DatasetChanges::builder().title("Second").version(Change::Clear).build().unwrap();
        let second = DatasetDraft::from(before.clone()).with(changes);
        let kept = before.resources.iter().cloned().map(ResourceDraft::from);
        datasets.update(&before.id, &second).resources(kept).send().await.unwrap();

        let after = show().await.unwrap();
        let mut expected = before;
        expected.title = Some("Second".to_owned());
        expected.version = Some(String::new());
        expected.metadata_modified = after.metadata_modified;
        // CKAN guesses the type of a link, and a resource we send back gets the time of the call.
        for (resource, updated) in expected.resources.iter_mut().zip(&after.resources) {
            resource.metadata_modified = updated.metadata_modified;
        }
        expected.resources[0].mimetype = Some("text/csv".into());
        assert_eq!(after, expected, "{}", site.release.name);
        assert_eq!(resources.download(&*name, &file.id).send().await.unwrap().content, "a,b\n1,2\n");
        datasets.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_update_that_keeps_the_resources_is_refused_by_the_client_before_2_12() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("kept");
        let first = draft(&name, "First");
        let created = datasets.create(&first).resources([link("a"), link("b")]).send().await.unwrap();

        let second = draft(&name, "Second");
        let keep = datasets.update(&*name, &second).resources(Resources::Keep).send().await;
        if site.release.name == "2.12" {
            let updated = keep.unwrap();
            assert_eq!((updated.title.as_deref(), updated.resources), (Some("Second"), created.resources));
        } else {
            assert!(matches!(keep, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        }

        // A client that doesn't know the release doesn't send this to any site.
        let unknowing = client.with_profile(SiteProfile::unknown());
        let third = draft(&name, "Third");
        let refused = unknowing.datasets().update(&*name, &third).resources(Resources::Keep).send().await;
        assert!(matches!(refused, Err(ClientError::Unsupported(Unsupported::UnknownRelease { .. }))));
        let shown = datasets.show(&*name).send().await.unwrap();
        assert_ne!(shown.title.as_deref(), Some("Third"));
        assert_eq!(resource_names(&shown), ["a", "b"]);
        datasets.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_table_is_still_one_after_an_update_that_sends_its_resource_back() {
    for site in sites() {
        let client = admin(&site).await;
        let name = unused_name("table");
        let title = draft(&name, "Table");
        client.datasets().create(&title).send().await.unwrap();
        let table = json!({ "resource": { "package_id": name, "name": "table" }, "fields": [{ "id": "a", "type": "text" }] });
        client.send(&AnyAction::new("datastore_create", table)).await.unwrap();
        let created = client.datasets().show(&*name).send().await.unwrap();
        assert_eq!(created.resources[0].datastore_active, Some(true));

        let update = client.datasets().update(&*name, &title).resources(created.resources);
        assert_eq!(update.send().await.unwrap().resources[0].datastore_active, Some(true));
        client.datasets().purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_patch_changes_what_it_names() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("patched");
        let first = DatasetDraft::builder()
            .name(&*name)
            .title("First")
            .notes("Kept.")
            .version("1.0")
            .owner_org(ORGANIZATION)
            .build()
            .unwrap();
        datasets.create(&first).resources([link("a")]).send().await.unwrap();

        let changes = DatasetChanges::builder().title("Second").version(Change::Clear).build().unwrap();
        let patched = datasets.patch(&*name, &changes).send().await.unwrap();
        assert_eq!((patched.title.as_deref(), patched.notes.as_deref()), (Some("Second"), Some("Kept.")));
        assert_eq!((patched.version.as_deref(), resource_names(&patched)), (Some(""), vec!["a"]));

        let none: [ResourceDraft; 0] = [];
        let changes = DatasetChanges::builder().build().unwrap();
        let patched = datasets.patch(&*name, &changes).resources(none).send().await.unwrap();
        assert_eq!((patched.title.as_deref(), patched.resources.len()), (Some("Second"), 0));
        datasets.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_patch_changes_what_a_dataset_is() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let (name, other) = (unused_name("other"), unused_name("other-renamed"));
        let report = DatasetDraft::builder()
            .name(&*name)
            .title("Other")
            .dataset_type("report")
            .owner_org(ORGANIZATION);
        let created = datasets.create(&report.build().unwrap()).send().await.unwrap();
        let changes = DatasetChanges::builder()
            .name(&*other)
            .dataset_type("another")
            .state(State::Draft)
            .groups(["seeded-group"])
            .plugin_data(OtherFields::default().with("tests", OtherFields::default().with("kept", true)))
            .build()
            .unwrap();
        datasets.patch(&*name, &changes).send().await.unwrap();
        let shown = datasets.show(&*other).include_plugin_data().send().await.unwrap();
        assert_eq!((&shown.id, shown.title.as_deref()), (&created.id, Some("Other")));
        // CKAN silently keeps the type a dataset was created with.
        assert_eq!((shown.dataset_type.as_str(), shown.state), ("report", Some(State::Draft)));
        assert_eq!(shown.groups[0].name.as_str(), "seeded-group");
        assert_eq!(shown.plugin_data.unwrap().to_string(), r#"{"tests":{"kept":true}}"#);
        datasets.purge(&created.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_patch_clears_the_fields_of_a_dataset() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("cleared");
        let whole = DatasetDraft::builder()
            .name(&*name)
            .title("Cleared")
            .notes("a")
            .url("a")
            .version("a")
            .author("a")
            .author_email("a@example.org")
            .maintainer("a")
            .maintainer_email("a@example.org")
            .license_id("cc-by")
            .visibility(Visibility::Private)
            .owner_org(ORGANIZATION)
            .tags(["cleared"])
            .extras([("a", "b")])
            .build()
            .unwrap();
        datasets.create(&whole).send().await.unwrap();
        let clear = DatasetChanges::builder()
            .title(Change::Clear)
            .notes(Change::Clear)
            .url(Change::Clear)
            .version(Change::Clear)
            .author(Change::Clear)
            .author_email(Change::Clear)
            .maintainer(Change::Clear)
            .maintainer_email(Change::Clear)
            .license_id(Change::Clear)
            .tags([""; 0])
            .extras([("", ""); 0])
            .build()
            .unwrap();
        let cleared = datasets.patch(&*name, &clear).send().await.unwrap();
        // CKAN shows the name instead of the title.
        assert_eq!((cleared.title.as_deref(), cleared.visibility), (Some(&*name), Visibility::Private));
        assert_eq!((cleared.tags, cleared.extras), (Vec::new(), Vec::new()));
        let texts = [
            cleared.notes,
            cleared.url,
            cleared.version,
            cleared.author,
            cleared.author_email,
            cleared.maintainer,
            cleared.maintainer_email,
            cleared.license_id.map(|license| license.to_string()),
        ];
        assert!(texts.iter().flatten().all(String::is_empty), "{}: {texts:?}", site.release.name);
        datasets.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_private_dataset_stays_private_in_an_update_that_does_not_say_who_may_see_it() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("private");
        let private = DatasetDraft::builder()
            .name(&*name)
            .owner_org(ORGANIZATION)
            .visibility(Visibility::Private)
            .build()
            .unwrap();
        datasets.create(&private).send().await.unwrap();
        let silent = draft(&name, "Silent");
        let none: [ResourceDraft; 0] = [];
        let updated = datasets.update(&*name, &silent).resources(none).send().await.unwrap();
        assert_eq!((updated.title.as_deref(), updated.visibility), (Some("Silent"), Visibility::Private));
        datasets.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dataset_joins_a_group_that_is_named_by_its_id_or_its_name() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let group = datasets.show("seeded-dataset").send().await.unwrap().groups.remove(0);
        for key in [RecordKey::from(&group.id), group.id.as_str().into(), "seeded-group".into()] {
            let name = unused_name("grouped");
            let grouped = DatasetDraft::builder().name(&*name).owner_org(ORGANIZATION).groups([key]).build().unwrap();
            assert_eq!(datasets.create(&grouped).send().await.unwrap().groups, slice::from_ref(&group));
            datasets.purge(&*name).send().await.unwrap();
        }
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_editor_writes_datasets_of_the_organization_and_sets_nothing_that_is_for_a_sysadmin() {
    let time = date(2020, 1, 1).at(12, 0, 0, 0);
    for site in sites() {
        let profile = admin(&site).await.endpoint().profile().clone();
        let client = site.client("org-editor").with_profile(profile);
        let datasets = client.datasets();
        let name = unused_name("edited");
        let title = draft(&name, "Edited");
        let create = datasets.create(&title);
        if site.release.name == "2.12" {
            // CKAN takes the time only from a sysadmin, and silently ignores it for anyone else.
            assert_ne!(create.metadata_modified(time).send().await.unwrap().metadata_modified, time);
        } else {
            create.send().await.unwrap();
        }
        let with_id = datasets.create(&title).id("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4").send().await.unwrap_err();
        assert!(matches!(with_id.kind(), Some(ActionErrorKind::Validation(_))));
        let refused = datasets.purge(&*name).send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
        datasets.delete(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_time_of_the_last_change_is_set_by_a_sysadmin_from_2_12() {
    let time = date(2020, 1, 1).at(12, 0, 0, 0);
    for site in sites() {
        let client = admin(&site).await;
        let name = unused_name("dated");
        let dated = draft(&name, "Dated");
        let created = client.datasets().create(&dated).metadata_modified(time).send().await;
        if site.release.name == "2.12" {
            assert_eq!(created.unwrap().metadata_modified, time);
            let (second, third) = (time.with().day(2).build().unwrap(), time.with().day(3).build().unwrap());
            let replacing = draft(&name, "Changed");
            let update = client.datasets().update(&*name, &replacing).resources(Resources::Keep);
            assert_eq!(update.metadata_modified(second).send().await.unwrap().metadata_modified, second);
            let changes = DatasetChanges::builder().title("Patched").build().unwrap();
            let patch = client.datasets().patch(&*name, &changes).metadata_modified(third);
            assert_eq!(patch.send().await.unwrap().metadata_modified, third);
            client.datasets().purge(&*name).send().await.unwrap();
        } else {
            assert!(matches!(created, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
            assert_eq!(
                client.datasets().show(&*name).send().await.unwrap_err().kind(),
                Some(&ActionErrorKind::NotFound)
            );
        }
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_revision_changes_a_dataset_only_while_it_matches() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("revised");
        let first = draft(&name, "First");
        let described = ResourceDraft::builder().name("a").description("The first.").build();
        let created = datasets.create(&first).resources([described, link("b")]).send().await.unwrap();

        let resources = FieldPath::from("resources");
        let second = resources.item(&created.resources[1].id);
        let revised = datasets
            .revise(&*name)
            .matching("title", "First")
            .update("title", "Second")
            .update(second.field("description"), "The second.")
            .remove(resources.nth(0).field("description"))
            .add_resource(ResourceDraft::builder().name("c").build())
            .upload(resources.last(), Upload::new("c.csv", "a,b\n1,2\n"))
            .send()
            .await
            .unwrap();
        let revised: Dataset = revised.read().unwrap();
        assert_eq!((revised.title.as_deref(), revised.resources.len()), (Some("Second"), 3));
        let descriptions: Vec<_> = revised.resources.iter().map(|resource| resource.description.as_deref()).collect();
        assert_eq!(descriptions, [None, Some("The second."), None]);
        assert_eq!(
            (revised.resources[2].size, revised.resources[2].url_type.clone()),
            (Some(8), Some("upload".into()))
        );

        // The title isn't the one we expect any more.
        let late = datasets.revise(&created.id).matching("title", "First").update("title", "Third").send().await;
        let error = late.unwrap_err();
        let Some(ActionErrorKind::Validation(errors)) = error.kind() else {
            panic!("{error:?}");
        };
        assert_eq!(errors.of(["match"]), ["title"]);

        // The time of the last change tells us whether anything changed since we looked.
        let seen = datasets.show(&created.id).send().await.unwrap().metadata_modified;
        let rename = async |title: &str| {
            let rename = datasets.revise(&created.id).matching("metadata_modified", seen).update("title", title);
            rename.send().await
        };
        rename("Fourth").await.unwrap();
        assert!(matches!(rename("Fifth").await.unwrap_err().kind(), Some(ActionErrorKind::Validation(_))));

        let named = datasets
            .revise(&created.id)
            .keep("title")
            .remove("version")
            .include(["title"])
            .send()
            .await
            .unwrap();
        assert_eq!(named.names().collect::<Vec<_>>(), ["title"]);
        datasets.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_revision_keeps_a_part_of_a_list_and_returns_a_part_of_one() {
    /// What the revision returns.
    #[derive(Debug, PartialEq, Deserialize)]
    struct Returned {
        title: String,
        resources: Vec<Named>,
    }
    #[derive(Debug, PartialEq, Deserialize)]
    struct Named {
        name: String,
    }
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("kept");
        let created = datasets
            .create(&draft(&name, "Kept"))
            .resources([link("a"), link("b"), link("c")])
            .send()
            .await
            .unwrap();
        let (resources, second) = (FieldPath::from("resources"), &created.resources[1]);
        let revised = datasets
            .revise(&created.id)
            .keep(resources.item(&second.id))
            .keep("name")
            .keep("owner_org")
            .remove("*")
            .update("title", "Alone")
            .include([FieldPath::from("title"), resources.nth(0).field("name")])
            .send()
            .await
            .unwrap();
        assert_eq!(revised.names().collect::<Vec<_>>(), ["title", "resources"], "{}", site.release.name);
        let (title, name_of_second) = ("Alone".to_owned(), "b".to_owned());
        assert_eq!(
            revised.read::<Returned>().unwrap(),
            Returned {
                title,
                resources: vec![Named { name: name_of_second }]
            }
        );
        let left = datasets.show(&*name).send().await.unwrap();
        let ids: Vec<_> = left.resources.iter().map(|resource| &resource.id).collect();
        assert_eq!((ids, left.title.as_deref()), (vec![&second.id], Some("Alone")));
        assert_eq!(left.resources[0].url, second.url);
        datasets.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn ckan_reads_a_pattern_of_a_revision_at_one_level_and_up_to_its_first_asterisk() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        // CKAN 2.12 keeps a dataset's resources when the list of them is gone, as it does for an update without one.
        let without_list = if site.release.name == "2.12" { 2 } else { 0 };
        for (filter, left) in [
            (json!(["-resources__*__hash"]), 0),
            (json!(["-resources__*"]), 0),
            (json!(["-resources"]), without_list),
            (json!(["+resources__0", "-resources"]), without_list),
            (json!(["+resources__0", "+resources", "-resources__*", "-resources"]), 1),
        ] {
            let name = unused_name("patterns");
            let two = draft(&name, "Patterns");
            datasets.create(&two).resources([link("a"), link("b")]).send().await.unwrap();
            let returned = AnyAction::new("package_revise", json!({ "match__name": name, "filter": filter, "update__title": "Revised" }));
            let revised = client.send(&returned).await.unwrap();
            let resources = revised["package"]["resources"].as_array().unwrap().len();
            assert_eq!(resources, left, "{} {filter}", site.release.name);
            datasets.purge(&*name).send().await.unwrap();
        }
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_resources_of_a_dataset_are_reordered() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("reordered");
        let title = draft(&name, "Reordered");
        let created = datasets.create(&title).resources([link("a"), link("b"), link("c")]).send().await.unwrap();
        let last = &created.resources[2].id;
        let reordered = datasets.resource_reorder(&*name).order([last]).send().await.unwrap();
        assert_eq!((reordered.id.as_str(), &reordered.order[0], reordered.order.len()), (name.as_str(), last, 3));
        assert_eq!(resource_names(&datasets.show(&*name).send().await.unwrap()), ["c", "a", "b"]);
        datasets.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dataset_moves_to_another_organization() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("moved");
        let title = draft(&name, "Moved");
        datasets.create(&title).send().await.unwrap();
        find_in_index(&client, &name).await;
        datasets.owner_org_update(&*name, "seeded-parent-organization").send().await.unwrap();
        let organization = async || datasets.show(&*name).send().await.unwrap().organization.unwrap().name;
        // CKAN 2.12.2 leaves its search index behind and answers from it. The next patch starts from there and moves
        // the dataset back.
        let shown = if site.release.name == "2.12" {
            ORGANIZATION
        } else {
            "seeded-parent-organization"
        };
        assert_eq!(organization().await.as_str(), shown);
        let changes = DatasetChanges::builder().notes("Changed.").build().unwrap();
        datasets.patch(&*name, &changes).send().await.unwrap();
        assert_eq!(organization().await.as_str(), shown);

        for moved in ["seeded-parent-organization", ORGANIZATION] {
            let changes = DatasetChanges::builder().owner_org(moved).build().unwrap();
            datasets.patch(&*name, &changes).send().await.unwrap();
            assert_eq!(organization().await.as_str(), moved);
        }
        datasets.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_datasets_of_an_organization_change_together() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let names = [unused_name("bulk"), unused_name("bulk")];
        let mut ids: Vec<RecordId> = Vec::new();
        for name in &names {
            ids.push(datasets.create(&draft(name, "Bulk")).send().await.unwrap().id);
        }
        let organization = datasets.show(&ids[0]).send().await.unwrap().owner_org.unwrap();
        let of = |ids: &[RecordId]| ids.to_vec();

        datasets.bulk_update_private(&organization).datasets(of(&ids)).send().await.unwrap();
        for id in &ids {
            assert_eq!(datasets.show(id).send().await.unwrap().visibility, Visibility::Private);
        }
        // CKAN silently skips anything that isn't named by its id.
        datasets.bulk_update_public(&organization).datasets([&*names[0]]).send().await.unwrap();
        assert_eq!(datasets.show(&ids[0]).send().await.unwrap().visibility, Visibility::Private);
        datasets.bulk_update_public(&organization).datasets(of(&ids)).send().await.unwrap();
        assert_eq!(datasets.show(&ids[1]).send().await.unwrap().visibility, Visibility::Public);
        datasets.bulk_update_delete(&organization).datasets(of(&ids)).send().await.unwrap();
        for id in &ids {
            assert_eq!(datasets.show(id).send().await.unwrap().state, Some(State::Deleted));
            datasets.purge(id).send().await.unwrap();
        }
    }
}
