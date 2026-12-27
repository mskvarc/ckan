//! Operations on resources.

use crate::replay::{assert_whole, exchanges, read, replayed, sent};
use bytes::Bytes;
use ckan::{
    http::{
        ActionErrorKind,
        ApiEndpoint,
        Upload,
        decode,
        operation::{FormatAutocomplete, ResourceCreate, ResourceDelete, ResourcePatch, ResourceSearch, ResourceShow, ResourceUpdate},
    },
    model::{Change, OtherFields, Resource, ResourceChanges, ResourceDraft, ResourceFormat, UrlType},
};
use http::Response;
use jiff::civil::date;
use mediatype::{MediaType, names};
use serde::{Deserialize, Serialize};
use serde_json::json;

/// The file the recorded calls upload.
fn file() -> Upload {
    let csv = MediaType::new(names::TEXT, names::CSV);
    Upload::new("recorded.csv", "station,reading\nNorth,1.5\n").with_media_type(&csv)
}

#[test]
fn resource_show_shows_a_file_a_link_and_a_table() {
    let cases = [
        ("resource_show", Some("upload"), Some(false), Some(37)),
        ("resource_show.link", None, Some(false), None),
        ("resource_show.table", Some("datastore"), Some(true), None),
    ];
    for (name, url_type, datastore_active, size) in cases {
        for exchange in exchanges(name) {
            let resource = replayed(&ResourceShow::builder(sent(&exchange, "/body/id")).build(), &exchange);
            assert_whole(&resource, exchange.response.success());
            assert_eq!(resource.url_type.as_ref().map(UrlType::as_str), url_type);
            assert_eq!((resource.datastore_active, resource.size), (datastore_active, size));
            assert!(resource.other.is_empty());
        }
    }
}

#[test]
fn resource_search_finds_resources() {
    for exchange in exchanges("resource_search.several-terms") {
        let found = replayed(&ResourceSearch::builder([("name", "file"), ("format", "csv")]).build(), &exchange);
        assert_eq!((found.count, found.results.len()), (1, 1));
        assert_whole(&found.results[0], &exchange.response.success()["results"][0]);
        assert_eq!(found.results[0].datastore_active.is_none(), exchange.release == "2.12");
    }
    for mut exchange in exchanges("resource_search") {
        // CKAN also takes a single condition without a list around it, and that's how it was recorded.
        exchange.request["body"]["query"] = json!(["name:link"]);
        let search = ResourceSearch::builder([("name", "link")]).order_by("name").limit(5).offset(0).build();
        assert_eq!(replayed(&search, &exchange).results[0].name.as_deref(), Some("link"));
    }
}

#[test]
fn resource_create_sends_every_field_and_returns_the_resource() {
    for exchange in exchanges("resource_create") {
        let draft = ResourceDraft::builder()
            .url("https://example.org/created.csv")
            .name("created")
            .description("A link.")
            .format("csv")
            .hash("0123456789abcdef")
            .size(1024)
            .mimetype("text/csv")
            .mimetype_inner("text/csv")
            .resource_type("file")
            .cache_url("https://example.org/cache/created.csv")
            .cache_last_updated(date(2025, 1, 1).at(0, 0, 0, 0))
            .last_modified(date(2025, 1, 2).at(0, 0, 0, 0))
            .other(OtherFields::default().with("portal_field", "kept"))
            .build();
        let created = replayed(&ResourceCreate::builder(sent(&exchange, "/body/package_id"), &draft).build(), &exchange);
        assert_whole(&created, exchange.response.success());
        assert_eq!(created.format, ResourceFormat::from("CSV"));
        assert_eq!(created.other.to_string(), r#"{"portal_field":"kept"}"#);
    }
}

#[test]
fn the_fields_of_a_portal_are_read_into_a_type_of_the_caller_and_written_in_their_order() {
    /// The fields one portal adds to each resource.
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Portal {
        portal_field: String,
    }
    for exchange in exchanges("resource_create") {
        let create = read(&ResourceCreate::builder("a", &ResourceDraft::builder().build()).build(), &exchange);
        let portal: Portal = create.unwrap().result.other.read().unwrap();
        assert_eq!(
            portal,
            Portal {
                portal_field: "kept".to_owned()
            }
        );
        assert_eq!(OtherFields::try_new(&portal).unwrap().to_string(), r#"{"portal_field":"kept"}"#);
    }

    // What a site sends goes back unchanged, in the same order and with every digit.
    let recorded = &exchanges("resource_create").pop().unwrap();
    let fields = r#"{"zeta":{"b":[3.14159265358979323846264338,null],"a":true},"alpha":12345678901234567890123,"portal_field":"kept"}"#;
    let mut answer = recorded.response.success().to_string();
    answer = answer.replace(r#""portal_field":"kept""#, fields.trim_start_matches('{').trim_end_matches('}'));
    let envelope = format!(r#"{{"success":true,"result":{answer}}}"#);
    let draft = ResourceDraft::builder().build();
    let create = ResourceCreate::builder("a", &draft).build();
    let resource = decode(&create, Response::new(Bytes::from(envelope))).unwrap().result;
    assert_eq!(resource.other.to_string(), fields);

    let draft = ResourceDraft::builder().other(resource.other).build();
    let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).build().unwrap();
    let request = endpoint.request(&ResourceCreate::builder("a", &draft).build()).unwrap();
    assert_eq!(str::from_utf8(request.body()).unwrap(), format!(r#"{{"package_id":"a",{}"#, &fields[1..]));
}

#[test]
fn resource_create_uploads_a_file() {
    for exchange in exchanges("resource_create.upload") {
        let draft = ResourceDraft::builder().name("uploaded").build();
        let create = ResourceCreate::builder(sent(&exchange, "/form/package_id"), &draft).upload(file()).build();
        let created = replayed(&create, &exchange);
        assert_whole(&created, exchange.response.success());
        assert_eq!((created.url_type, created.size), (Some("upload".into()), Some(26)));
        assert!(created.url.ends_with("/download/recorded.csv"), "{}", created.url);
    }
}

#[test]
fn resource_update_replaces_a_resource() {
    for exchange in exchanges("resource_update") {
        let draft = ResourceDraft::builder().url("https://example.org/updated.csv").name("updated").build();
        let updated = replayed(&ResourceUpdate::builder(sent(&exchange, "/body/id"), &draft).build(), &exchange);
        assert_whole(&updated, exchange.response.success());
        assert_eq!((updated.name.as_deref(), updated.description), (Some("updated"), None));
    }
    for exchange in exchanges("resource_update.upload") {
        let draft = ResourceDraft::builder().name("updated").build();
        let update = ResourceUpdate::builder(sent(&exchange, "/form/id"), &draft).upload(file()).build();
        assert_eq!(replayed(&update, &exchange).url_type, Some("upload".into()));
    }
}

#[test]
fn resource_patch_changes_single_fields() {
    for exchange in exchanges("resource_patch") {
        let changes = ResourceChanges::builder().description("Patched.").build();
        let patched = replayed(&ResourcePatch::builder(sent(&exchange, "/body/id"), &changes).build(), &exchange);
        assert_whole(&patched, exchange.response.success());
        assert_eq!((patched.name.as_deref(), patched.description.as_deref()), (Some("updated"), Some("Patched.")));
    }
    for exchange in exchanges("resource_patch.upload") {
        let changes = ResourceChanges::builder().build();
        let patch = ResourcePatch::builder(sent(&exchange, "/form/id"), &changes).upload(file()).build();
        assert_eq!(replayed(&patch, &exchange).url_type, Some("upload".into()));
    }
}

#[test]
fn a_site_that_does_not_replace_a_file_says_so() {
    for exchange in exchanges("resource_patch.replaced-upload") {
        let changes = ResourceChanges::builder().build();
        let answer = read(&ResourcePatch::builder("a", &changes).upload(file()).build(), &exchange);
        if exchange.release != "2.12" {
            answer.unwrap();
            continue;
        }
        let error = answer.unwrap_err();
        let ActionErrorKind::Validation(errors) = &error.action_error().unwrap().kind else {
            panic!("{error:?}");
        };
        assert_eq!(errors.of(["upload"]).len(), 1);
    }
}

#[test]
fn a_patch_removes_a_value_with_an_empty_text() {
    let changes = ResourceChanges::builder().name("a").description(Change::Clear).size(Change::Clear).build();
    let patch = ResourcePatch::builder("a1b2", &changes).clear_upload().build();
    assert_eq!(
        serde_json::to_string(&patch).unwrap(),
        r#"{"id":"a1b2","name":"a","description":"","size":"","clear_upload":true}"#
    );
}

#[test]
fn a_resource_goes_back_with_every_field_a_client_can_set() {
    for exchange in exchanges("resource_create") {
        let mut expected = exchange.response.success().clone();
        let members = expected.as_object_mut().unwrap();
        members.retain(|name, value| !value.is_null() && !["package_id", "position", "state", "metadata_modified"].contains(&name.as_str()));
        let resource: Resource = serde_json::from_value(exchange.response.success().clone()).unwrap();
        assert_whole(&ResourceDraft::from(resource), &expected);
    }
}

#[test]
fn resource_delete_names_the_resource() {
    for exchange in exchanges("resource_delete") {
        replayed(&ResourceDelete::builder(sent(&exchange, "/body/id")).build(), &exchange);
    }
}

#[test]
fn format_autocomplete_returns_formats() {
    for exchange in exchanges("format_autocomplete") {
        let formats = replayed(&FormatAutocomplete::builder("cs").limit(5).build(), &exchange);
        assert_eq!(formats, [ResourceFormat::from("csv")]);
    }
}
