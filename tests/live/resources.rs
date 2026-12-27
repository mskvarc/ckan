//! Resources, with their files and downloads, on every test site.

use crate::{
    pieces::Pieces,
    site::{admin, sites, unused_id, unused_name},
};
use ckan::{
    client::{Client, ClientError, ReqwestTransport},
    http::{ActionErrorKind, FileStream, ResponseError, Upload},
    model::{Change, DatasetDraft, OtherFields, ResourceChanges, ResourceDraft, Visibility},
};
use futures_util::TryStreamExt;
use jiff::civil::{DateTime, date};
use serde::Deserialize;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

/// Creates a dataset with a name no other test uses, and returns the name.
async fn dataset(client: &Client<ReqwestTransport>, label: &str, visibility: Visibility) -> String {
    let name = unused_name(label);
    let draft = DatasetDraft::builder()
        .name(&*name)
        .owner_org("seeded-organization")
        .visibility(visibility)
        .build();
    client.datasets().create(&draft.unwrap()).send().await.unwrap();
    name
}

/// A draft that sets every field of a resource, except its id and when it was created.
fn whole(time: DateTime) -> ResourceDraft {
    ResourceDraft::builder()
        .url("https://example.org/a.csv")
        .name("a")
        .description("a")
        .format("CSV")
        .hash("a")
        .size(5)
        .mimetype("text/csv")
        .mimetype_inner("text/csv")
        .resource_type("file")
        .url_type("a")
        .cache_url("https://example.org/a")
        .cache_last_updated(time)
        .last_modified(time)
        .build()
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_resource_is_created_changed_and_deleted() {
    for site in sites() {
        let client = admin(&site).await;
        let resources = client.resources();
        let dataset = dataset(&client, "resource", Visibility::Public).await;
        let draft = ResourceDraft::builder()
            .name("Readings")
            .description("Hourly means.")
            .url("https://example.org/readings.csv")
            .format("csv")
            .created(date(2024, 5, 6).at(7, 8, 9, 0))
            .other(OtherFields::default().with("columns", 3))
            .build();
        let created = resources.create(&*dataset, &draft).send().await.unwrap();
        assert_eq!((created.format.as_str(), created.other.to_string()), ("CSV", r#"{"columns":3}"#.to_owned()));
        assert_eq!(created.created, Some(date(2024, 5, 6).at(7, 8, 9, 0)));

        let changes = ResourceChanges::builder().description("Daily means.").size(5).build();
        let patched = resources.patch(&created.id, &changes).send().await.unwrap();
        assert_eq!(
            (patched.name.as_deref(), patched.description.as_deref()),
            (Some("Readings"), Some("Daily means."))
        );
        assert_eq!((patched.size, patched.other.to_string()), (Some(5), r#"{"columns":3}"#.to_owned()));

        // An update loses the description and the portal's own fields, but keeps the name and the size.
        let draft = ResourceDraft::builder().url("https://example.org/other.csv").build();
        let updated = resources.update(&created.id, &draft).send().await.unwrap();
        assert_eq!((updated.url.as_str(), updated.description.as_deref()), ("https://example.org/other.csv", None));
        assert_eq!(
            (updated.name.as_deref(), updated.size, updated.other.is_empty()),
            (Some("Readings"), Some(5), true)
        );

        // A resource goes back to the site as a draft, and stays what it is.
        let again = resources.update(&created.id, &updated.clone().into()).send().await.unwrap();
        assert_eq!(
            (again.url, again.name, again.size, again.created),
            (updated.url, updated.name, updated.size, updated.created)
        );
        let clear = ResourceChanges::builder().name(Change::Clear).size(Change::Clear).build();
        let cleared = resources.update(&created.id, &draft.with(clear)).send().await.unwrap();
        assert_eq!((cleared.name.as_deref(), cleared.size), (Some(""), None));

        resources.delete(&created.id).send().await.unwrap();
        assert_eq!(resources.show(&created.id).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
        client.datasets().purge(&*dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_update_sets_every_field_and_a_patch_when_the_resource_was_created() {
    let time = date(2025, 1, 2).at(3, 4, 5, 0);
    for site in sites() {
        let client = admin(&site).await;
        let resources = client.resources();
        let dataset = dataset(&client, "whole", Visibility::Public).await;
        let id = unused_id();
        let bare = ResourceDraft::builder().id(&*id).url("https://example.org/b.csv").build();
        let created = resources.create(&*dataset, &bare).send().await.unwrap();
        assert_eq!(created.id.as_str(), id);

        let updated = resources.update(&created.id, &whole(time)).send().await.unwrap();
        let of_site = ResourceChanges::builder()
            .id(&created.id)
            .created(created.created.unwrap())
            .other(OtherFields::default().with("datastore_active", false))
            .build();
        let expected = whole(time).with(of_site);
        assert_eq!(ResourceDraft::from(updated), expected, "{}", site.release.name);
        let changes = ResourceChanges::builder().created(time).build();
        assert_eq!(resources.patch(&created.id, &changes).send().await.unwrap().created, Some(time));
        client.datasets().purge(&*dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_patch_clears_every_field_that_can_be_empty() {
    let time = date(2025, 1, 2).at(3, 4, 5, 0);
    for site in sites() {
        let client = admin(&site).await;
        let dataset = dataset(&client, "cleared", Visibility::Public).await;
        let draft = whole(time);
        let created = client.resources().create(&*dataset, &draft).send().await.unwrap();
        let clear = ResourceChanges::builder()
            .url(Change::Clear)
            .name(Change::Clear)
            .description(Change::Clear)
            .format(Change::Clear)
            .hash(Change::Clear)
            .size(Change::Clear)
            .mimetype(Change::Clear)
            .mimetype_inner(Change::Clear)
            .resource_type(Change::Clear)
            .url_type(Change::Clear)
            .cache_url(Change::Clear)
            .cache_last_updated(Change::Clear)
            .last_modified(Change::Clear)
            .build();
        let cleared = client.resources().patch(&created.id, &clear).send().await.unwrap();
        assert_eq!((cleared.size, cleared.cache_last_updated, cleared.last_modified), (None, None, None));
        let texts = [
            Some(cleared.url),
            cleared.name,
            cleared.description,
            Some(cleared.format.to_string()),
            Some(cleared.hash.to_string()),
            cleared.mimetype.map(|mimetype| mimetype.to_string()),
            cleared.mimetype_inner.map(|mimetype| mimetype.to_string()),
            cleared.resource_type.map(|resource_type| resource_type.to_string()),
            cleared.url_type.map(|url_type| url_type.to_string()),
            cleared.cache_url,
        ];
        assert!(texts.iter().flatten().all(String::is_empty), "{}: {texts:?}", site.release.name);
        client.datasets().purge(&*dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_file_is_uploaded_with_every_kind_of_argument_and_downloaded() {
    /// The portal's own fields.
    #[derive(Deserialize)]
    struct Portal {
        columns: u8,
        checked: bool,
        nested: OtherFields,
    }
    let content = "station,reading\nSever \u{201e}A\u{201c},1.5\n";
    for site in sites() {
        let client = admin(&site).await;
        let resources = client.resources();
        let dataset = dataset(&client, "uploaded", Visibility::Private).await;
        // A form can only hold text. These values come through because the arguments are sent as JSON.
        let other = OtherFields::default()
            .with("columns", 2)
            .with("checked", true)
            .with("nested", OtherFields::default().with("a \"b\" % \\ č", "\n"));
        let draft = ResourceDraft::builder().name("Merania \"A\"; 100 %").other(other).build();
        let file = Upload::new("merania 1.csv", content);
        let created = resources.create(&*dataset, &draft).upload(file).send().await.unwrap();
        assert_eq!(created.name.as_deref(), Some("Merania \"A\"; 100 %"));
        assert_eq!(created.size, i64::try_from(content.len()).ok());
        let portal: Portal = created.other.read().unwrap();
        assert_eq!((portal.columns, portal.checked), (2, true));
        assert_eq!(portal.nested.to_string(), r#"{"a \"b\" % \\ č":"\n"}"#);

        let downloaded = resources.download(&*dataset, &created.id).send().await.unwrap();
        assert_eq!(downloaded.content, content);
        assert_eq!(downloaded.media_type().unwrap().essence().to_string(), "text/csv");
        let pieces = resources.download(&*dataset, &created.id).stream().await.unwrap();
        assert_eq!(pieces.try_collect::<Vec<_>>().await.unwrap().concat(), content.as_bytes());

        // Only a member may read the file, and an anonymous client gets a page instead of it.
        let refused = site.anonymous().resources().download(&*dataset, &created.id).send().await.unwrap_err();
        assert!(matches!(&refused, ClientError::Response(ResponseError::NoFile { response }) if response.status() == 403));
        let missing = resources.download(&*dataset, "no-such-resource").stream().await.unwrap_err();
        assert!(matches!(&missing, ClientError::Response(ResponseError::NoFile { response }) if response.status() == 404));

        // A link takes the place of the file.
        let changes = ResourceChanges::builder().url("https://example.org/moved.csv").build();
        let patched = resources.patch(&created.id, &changes).clear_upload().send().await.unwrap();
        let other = resources.create(&*dataset, &draft).upload(Upload::new("b.csv", "1")).send().await.unwrap();
        let link = ResourceDraft::builder().url("https://example.org/moved.csv").build();
        let updated = resources.update(&other.id, &link).clear_upload().send().await.unwrap();
        for moved in [patched, updated] {
            assert_eq!(&*moved.url, "https://example.org/moved.csv");
            assert_eq!(moved.url_type.map(|url_type| url_type.to_string()).unwrap_or_default(), "");
        }
        client.datasets().purge(&*dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_file_is_replaced_unless_the_site_keeps_files_in_a_configured_storage() {
    for site in sites() {
        let client = admin(&site).await;
        let resources = client.resources();
        let dataset = dataset(&client, "replaced-file", Visibility::Public).await;
        let draft = ResourceDraft::builder().name("Readings").build();
        let created = resources.create(&*dataset, &draft).upload(Upload::new("a.csv", "1")).send().await.unwrap();

        let unchanged = ResourceChanges::builder().build();
        let patched = resources.patch(&created.id, &unchanged).upload(Upload::new("b.csv", "22")).send().await;
        let updated = resources.update(&created.id, &draft).upload(Upload::new("c.csv", "333")).send().await;
        let content = resources.download(&*dataset, &created.id).send().await.unwrap().content;
        if site.release.name == "2.12" {
            for refused in [patched, updated] {
                let error = refused.unwrap_err();
                let Some(ActionErrorKind::Validation(errors)) = error.kind() else {
                    panic!("{error:?}");
                };
                assert_eq!(errors.of(["upload"]).len(), 1);
            }
            assert_eq!(content, "1");
        } else {
            assert_eq!((patched.unwrap().size, updated.unwrap().size), (Some(2), Some(3)));
            assert_eq!(content, "333");
        }
        client.datasets().purge(&*dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_large_file_is_uploaded_and_downloaded_piece_by_piece() {
    /// 70 MB, in pieces of 64 KB.
    const SIZE: u64 = 70 * 1024 * 1024;
    for site in sites() {
        let client = admin(&site).await;
        let resources = client.resources();
        let dataset = dataset(&client, "large", Visibility::Public).await;
        let draft = ResourceDraft::builder().name("large").build();
        let file = FileStream::new("large.bin", SIZE, Pieces::of(SIZE));
        let created = resources.create(&*dataset, &draft).send_streaming(file).await.unwrap();
        assert_eq!(created.size, i64::try_from(SIZE).ok(), "release {}", site.release.name);

        let mut download = resources.download(&*dataset, &created.id).stream().await.unwrap();
        assert_eq!(download.remaining(), Some(SIZE));
        let mut expected = Pieces::of(SIZE);
        while let Some(piece) = download.next().await {
            expected.assert_continues_with(&piece.unwrap());
        }
        expected.assert_at_end();
        client.datasets().purge(&*dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_download_that_leaves_the_site_does_not_carry_the_token() {
    let elsewhere = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_string("a,b\n"))
        .mount(&elsewhere)
        .await;
    for site in sites() {
        let client = admin(&site).await;
        let dataset = dataset(&client, "elsewhere", Visibility::Public).await;
        let draft = ResourceDraft::builder().url(format!("{}/data.csv", elsewhere.uri())).build();
        let link = client.resources().create(&*dataset, &draft).send().await.unwrap();
        let download = client.resources().download(&*dataset, &link.id);
        assert_eq!(download.clone().send().await.unwrap().content, "a,b\n");
        assert_eq!(download.stream().await.unwrap().next().await.unwrap().unwrap(), "a,b\n");
        client.datasets().purge(&*dataset).send().await.unwrap();
    }
    let requests = elsewhere.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2 * sites().len());
    for request in requests {
        assert_eq!((request.method.as_str(), request.url.path()), ("GET", "/data.csv"));
        assert!(!request.headers.contains_key("authorization"));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn resources_and_formats_are_found_by_what_is_in_them() {
    for site in sites() {
        let client = site.anonymous();
        let resources = client.resources();
        let conditions = [("name", "link"), ("description", "KEPT elsewhere")];
        let found = resources.search(conditions).order_by("created").limit(5).offset(0).send().await.unwrap();
        assert_eq!((found.count, found.results[0].name.as_deref()), (1, Some("link")));
        let shown = resources.show(&found.results[0].id).send().await.unwrap();
        assert_eq!((shown.url, shown.datastore_active), (found.results[0].url.clone(), Some(false)));

        let refused = resources.search([("no_such_field", "a")]).send().await.unwrap_err();
        assert!(matches!(refused.kind(), Some(ActionErrorKind::Validation(_))));
        let formats = resources.format_autocomplete("cs").limit(5).send().await.unwrap();
        assert_eq!(formats[0].as_str(), "csv");
    }
}
