//! Operations on datasets.

use crate::{
    operations::profile,
    recorded::Exchange,
    release::supported,
    replay::{Replay, assert_whole, assert_within, exchanges, read, replayed, sent},
};
use ckan::{
    client::ClientError,
    http::{
        ActionErrorKind,
        ApiEndpoint,
        RequestError,
        SiteProfile,
        Unsupported,
        Upload,
        operation::{
            BulkUpdateDelete,
            BulkUpdatePrivate,
            BulkUpdatePublic,
            CallPart,
            CurrentPackageListWithResources,
            DatasetPurge,
            Operation,
            PackageAutocomplete,
            PackageCreate,
            PackageDelete,
            PackageList,
            PackageOwnerOrgUpdate,
            PackagePatch,
            PackageResourceReorder,
            PackageRevise,
            PackageSearch,
            PackageShow,
            PackageUpdate,
            Requirement,
            SiteReaction,
        },
    },
    model::{
        CkanVersion,
        Dataset,
        DatasetChanges,
        DatasetDraft,
        DatasetName,
        FacetField,
        FacetItem,
        FieldPath,
        MatchedField,
        OtherFields,
        RecordId,
        Resource,
        ResourceDraft,
        Resources,
        State,
        Visibility,
    },
    query::solr::{Order, Query},
};
use jiff::civil::date;
use mediatype::{MediaType, names};
use serde::Deserialize;
use serde_json::{Value, json};

/// The exchange of a call that leaves out the lists a draft always has, with those lists added as empty ones.
fn with_empty_lists(mut exchange: Exchange) -> Exchange {
    let body = exchange.request["body"].as_object_mut().unwrap();
    body.extend(["tags", "groups", "extras"].map(|list| (list.to_owned(), json!([]))));
    exchange
}

/// The dataset the recorded calls write.
fn draft(title: &str, plugin_data: Option<OtherFields>) -> DatasetDraft {
    DatasetDraft::builder()
        .name("recorded-dataset")
        .title(title)
        .notes("An invented dataset.")
        .url("https://example.org/dataset")
        .version("1.0")
        .author("Ada Author")
        .author_email("ada.author@example.org")
        .maintainer("Mika Maintainer")
        .maintainer_email("mika.maintainer@example.org")
        .license_id("cc-by")
        .visibility(Visibility::Public)
        .state(State::Active)
        .dataset_type("dataset")
        .owner_org("seeded-organization")
        .tags(["recorded", "air quality"])
        .groups(["seeded-group"])
        .extras([("frequency", "monthly")])
        .maybe_plugin_data(plugin_data)
        .build()
        .unwrap()
}

/// The first resource the recorded calls write.
fn first_resource() -> ResourceDraft {
    ResourceDraft::builder()
        .name("first")
        .url("https://example.org/first.csv")
        .format("CSV")
        .description("The first file.")
        .mimetype("text/csv")
        .size(12)
        .build()
}

#[test]
fn package_search_finds_datasets() {
    for exchange in exchanges("package_search") {
        let search = PackageSearch::builder().q(Query::verbatim("name:seeded-dataset")).build();
        let found = replayed(&search, &exchange);
        assert_eq!((found.count, found.sort.as_deref()), (1, Some("score desc, metadata_modified desc")));
        assert_whole(&found.results[0], &exchange.response.success()["results"][0]);
        assert_eq!(found.search_facets.iter().count(), 0);
        // `facets` is a field that CKAN deprecated, not one that a plugin added.
        assert!(found.other.is_empty());
    }
}

#[test]
fn package_search_sends_what_narrows_it() {
    for exchange in exchanges("package_search.narrowed") {
        let search = PackageSearch::builder()
            .q(Query::everything())
            .fq_list([Query::verbatim("organization:seeded-organization"), Query::verbatim("state:active")])
            .sort([Order::descending("metadata_modified")])
            .rows(2)
            .start(0)
            .include_drafts()
            .include_deleted()
            .include_private()
            .use_default_schema()
            .build();
        let found = replayed(&search, &exchange);
        assert_eq!((found.count, found.results.len()), (3, 2));
        assert!(found.results.iter().any(|dataset| dataset.visibility == Visibility::Private));
    }
}

#[test]
fn package_search_counts_the_values_of_fields() {
    for exchange in exchanges("package_search.facets") {
        let search = PackageSearch::builder()
            .rows(0)
            .facet_field(["organization", "tags"])
            .facet_limit(5)
            .facet_mincount(1)
            .build();
        let found = replayed(&search, &exchange);
        let items = |name: &str| found.search_facets.of(&FacetField::from(name)).map(|facet| facet.items.as_slice());
        let organizations: Vec<_> = items("organization").unwrap().iter().map(shown).collect();
        assert_eq!(organizations, [("seeded-organization", "Seeded organisation", 2)]);
        assert_eq!(items("tags").unwrap().len(), 2);
        assert!(items("groups").is_none());
        assert!(found.search_facets.other.is_empty());
    }
}

/// A value of a field, with its count.
fn shown(item: &FacetItem) -> (&str, &str, u64) {
    (&item.name, item.display_name.as_deref().unwrap(), item.count)
}

#[test]
fn package_search_keeps_what_a_plugin_puts_among_the_facets() {
    // One of the portals we sampled has a list and a table there.
    let mut exchange = exchanges("package_search.facets").pop().unwrap();
    exchange.response.body["result"]["search_facets"]["queries"] = json!([{ "count": 1 }]);
    let found = read(&PackageSearch::builder().build(), &exchange).unwrap().result.search_facets;
    assert_eq!(found.iter().count(), 2);
    assert_eq!(found.other[&FacetField::from("queries")].to_string(), r#"[{"count":1}]"#);
}

#[test]
fn package_show_shows_a_dataset() {
    for exchange in exchanges("package_show") {
        let dataset = replayed(&PackageShow::builder("seeded-dataset").build(), &exchange);
        assert_whole(&dataset, exchange.response.success());
        assert_eq!(dataset.name.as_str(), "seeded-dataset");
        assert_eq!((dataset.visibility, &dataset.state), (Visibility::Public, &Some(State::Active)));
        assert_eq!(dataset.organization.unwrap().name.as_str(), "seeded-organization");
        assert_eq!(dataset.groups[0].display_name.as_deref(), Some("Seeded group"));
        assert_eq!((dataset.extras[0].key.as_str(), dataset.extras[0].value.as_str()), ("contact", "example.org"));
        let resources: Vec<_> = dataset.resources.iter().map(|resource| resource.name.as_deref()).collect();
        assert_eq!(resources, [Some("link"), Some("file"), Some("table")]);
        assert!(dataset.other.is_empty());
    }
}

#[test]
fn a_draft_of_a_dataset_has_what_a_client_can_set_of_it_and_nothing_else() {
    for exchange in exchanges("package_show") {
        let recorded = exchange.response.success();
        let shown = replayed(&PackageShow::builder("seeded-dataset").build(), &exchange);
        let draft = serde_json::to_value(DatasetDraft::from(shown)).unwrap();
        assert_within(&draft, recorded);
        let fields: Vec<&str> = draft.as_object().unwrap().keys().map(String::as_str).collect();
        let texts = [
            "name",
            "title",
            "notes",
            "url",
            "version",
            "author",
            "author_email",
            "maintainer",
            "maintainer_email",
        ];
        let rest = ["license_id", "private", "state", "type", "owner_org", "tags", "groups", "extras"];
        assert_eq!(fields, [&texts[..], &rest[..]].concat());
        assert_eq!(draft["groups"], json!([{ "id": recorded["groups"][0]["id"] }]));
        assert_eq!(draft["tags"][0], json!({ "name": recorded["tags"][0]["name"] }));
    }
}

#[test]
fn package_show_sends_its_options() {
    for exchange in exchanges("package_show.options") {
        let show = PackageShow::builder("seeded-dataset").use_default_schema().include_plugin_data().build();
        assert_whole(&replayed(&show, &exchange), exchange.response.success());
    }
}

#[test]
fn every_dataset_that_was_recorded_is_read_whole() {
    let names = [
        "package_show.after-bulk-update-delete",
        "package_show.after-owner-org-update",
        "package_show.deleted",
        "package_show.private",
        "package_create.smallest",
        "package_create.extra-id",
        "package_patch.cleared",
        "package_update.metadata-modified",
        "package_update.unchanged",
    ];
    for exchange in names.into_iter().flat_map(exchanges) {
        let recorded = exchange.response.success();
        assert_whole(&serde_json::from_value::<Dataset>(recorded.clone()).unwrap(), recorded);
    }
}

#[test]
fn package_list_lists_names() {
    for exchange in exchanges("package_list") {
        let names = replayed(&PackageList::builder().build(), &exchange);
        assert_eq!(
            names.iter().map(DatasetName::as_str).collect::<Vec<_>>(),
            ["seeded-dataset", "seeded-related-dataset"]
        );
    }
    for exchange in exchanges("package_list.page") {
        let names = replayed(&PackageList::builder().limit(1).offset(1).build(), &exchange);
        assert_eq!(names, ["seeded-related-dataset".parse().unwrap()]);
    }
}

#[test]
fn package_autocomplete_says_what_matches() {
    for exchange in exchanges("package_autocomplete") {
        let suggestions = replayed(&PackageAutocomplete::builder("seeded").limit(3).build(), &exchange);
        let first = suggestions.iter().find(|suggestion| suggestion.name.as_str() == "seeded-dataset").unwrap();
        assert_eq!((first.title.as_deref(), first.match_field), (Some("Seeded dataset"), MatchedField::Name));
        assert_eq!(first.match_displayed, "seeded-dataset");
    }
}

#[test]
fn current_package_list_with_resources_lists_datasets() {
    for exchange in exchanges("current_package_list_with_resources") {
        let datasets = replayed(&CurrentPackageListWithResources::builder().limit(2).offset(0).build(), &exchange);
        for (dataset, recorded) in datasets.iter().zip(exchange.response.success().as_array().unwrap()) {
            assert_whole(dataset, recorded);
        }
    }
}

#[test]
fn package_create_sends_every_field_and_returns_the_dataset() {
    for exchange in exchanges("package_create") {
        let second = ResourceDraft::builder()
            .name("second")
            .url("https://example.org/second.json")
            .format("JSON")
            .other(OtherFields::default().with("portal_field", "kept"))
            .build();
        let plugin_data = OtherFields::try_new(&json!({ "recorder": { "note": "kept" } })).unwrap();
        let draft = draft("Recorded dataset", Some(plugin_data));
        let created = replayed(&PackageCreate::builder(&draft).resources([first_resource(), second]).build(), &exchange);
        assert_whole(&created, exchange.response.success());
        assert_eq!(created.resources[1].other.to_string(), r#"{"portal_field":"kept"}"#);
        // Only 2.10 and 2.11 return it.
        assert_eq!(created.plugin_data.is_some(), exchange.release != "2.12");
    }
}

#[test]
fn package_create_takes_an_id() {
    for exchange in exchanges("package_create.id").into_iter().map(with_empty_lists) {
        let id = RecordId::from(sent(&exchange, "/body/id"));
        let draft = DatasetDraft::builder()
            .name("recorded-chosen-id")
            .owner_org("seeded-organization")
            .build()
            .unwrap();
        assert_eq!(replayed(&PackageCreate::builder(&draft).id(&id).build(), &exchange).id, id);
    }
}

#[test]
fn package_update_replaces_a_dataset_and_its_resources() {
    for exchange in exchanges("package_update") {
        let id = sent(&exchange, "/body/id");
        let kept = &exchange.response.success()["resources"][0];
        let kept = ResourceDraft::from(serde_json::from_value::<Resource>(kept.clone()).unwrap());
        let draft = draft("Updated title", None);
        let updated = replayed(&PackageUpdate::builder(id, &draft).resources([kept]).build(), &exchange);
        assert_whole(&updated, exchange.response.success());
        assert_eq!((updated.title.as_deref(), updated.resources.len()), (Some("Updated title"), 1));
    }
}

#[test]
fn package_update_that_keeps_the_resources_names_none() {
    let draft = DatasetDraft::builder().name("a-dataset").build().unwrap();
    let keep = PackageUpdate::builder("a-dataset", &draft).resources(Resources::Keep).build();
    for release in supported() {
        let arguments = keep.arguments(&profile(&release)).unwrap();
        assert_eq!(format!("{arguments:?}"), r#"Arguments(["id", "name", "tags", "groups", "extras"])"#);
    }
    let exchange = exchanges("package_update.without-resources").pop().unwrap();
    assert_eq!(read(&keep, &exchange).unwrap().result.resources.len(), 1);
}

#[tokio::test]
async fn package_update_that_keeps_the_resources_is_sent_only_to_a_site_that_keeps_them() {
    let draft = DatasetDraft::builder().name("a-dataset").build().unwrap();
    let (client, replay) = Replay::client(&exchanges("package_update.without-resources").pop().unwrap());
    let keep = |profile: SiteProfile| {
        let client = client.with_profile(profile);
        let draft = &draft;
        async move { client.datasets().update("a-dataset", draft).resources(Resources::Keep).send().await }
    };
    let resources = CallPart::Argument("resources".into());
    for release in ["2.10.11", "2.11.8"] {
        let refused = keep(SiteProfile::builder().version(release.parse().unwrap()).build()).await.unwrap_err();
        assert!(matches!(refused, ClientError::Unsupported(Unsupported::OlderRelease { part, .. }) if part == resources));
    }
    let refused = keep(SiteProfile::unknown()).await.unwrap_err();
    assert!(matches!(refused, ClientError::Unsupported(Unsupported::UnknownRelease { part, .. }) if part == resources));
    assert_eq!(replay.requests().len(), 0);

    keep(SiteProfile::builder().version(CkanVersion::new(2, 12, 0)).build()).await.unwrap();
    assert_eq!(replay.requests().len(), 1);
}

#[test]
fn package_patch_sends_what_changes() {
    for exchange in exchanges("package_patch") {
        let changes = DatasetChanges::builder().title("Patched title").build().unwrap();
        let patched = replayed(&PackagePatch::builder(sent(&exchange, "/body/id"), &changes).build(), &exchange);
        assert_whole(&patched, exchange.response.success());
        assert_eq!((patched.title.as_deref(), patched.resources.len()), (Some("Patched title"), 2));
    }
    for exchange in exchanges("package_patch.cleared") {
        let nothing: [(&str, &str); 0] = [];
        let changes = DatasetChanges::builder().notes("").extras(nothing).build().unwrap();
        let patched = replayed(&PackagePatch::builder(sent(&exchange, "/body/id"), &changes).build(), &exchange);
        assert_eq!(patched.extras, []);
    }
}

#[test]
fn package_patch_without_resources_keeps_them_and_with_an_empty_list_removes_them() {
    for exchange in exchanges("package_patch.without-resources") {
        let changes = DatasetChanges::builder().title("Kept").build().unwrap();
        let patched = replayed(&PackagePatch::builder(sent(&exchange, "/body/id"), &changes).build(), &exchange);
        assert_eq!(patched.resources.len(), 2);
    }
    for exchange in exchanges("package_patch.no-resources") {
        let changes = DatasetChanges::builder().build().unwrap();
        let none: [ResourceDraft; 0] = [];
        let patch = PackagePatch::builder(sent(&exchange, "/body/id"), &changes).resources(none).build();
        assert_eq!(replayed(&patch, &exchange).resources, []);
    }
}

#[test]
fn the_time_of_the_last_change_is_sent_only_to_a_site_that_takes_it() {
    let time = date(2020, 1, 1).at(0, 0, 0, 0);
    let exchange = with_empty_lists(exchanges("package_create.metadata-modified").pop().unwrap());
    let draft = DatasetDraft::builder()
        .name("recorded-metadata-modified")
        .owner_org("seeded-organization")
        .build()
        .unwrap();
    let created = replayed(&PackageCreate::builder(&draft).metadata_modified(time).build(), &exchange);
    assert_eq!(created.metadata_modified, time);

    let exchange = exchanges("package_patch.metadata-modified").pop().unwrap();
    let changes = DatasetChanges::builder().title("Patched").build().unwrap();
    let time = date(2020, 1, 3).at(0, 0, 0, 0);
    let patch = PackagePatch::builder(sent(&exchange, "/body/id"), &changes).metadata_modified(time).build();
    assert_eq!(replayed(&patch, &exchange).metadata_modified, time);

    let none: [ResourceDraft; 0] = [];
    let requirements = [
        PackageCreate::builder(&draft).metadata_modified(time).build().requirement(),
        PackageUpdate::builder("a", &draft)
            .resources(none)
            .metadata_modified(time)
            .build()
            .requirement(),
        patch.requirement(),
        PackageRevise::builder("a").update("metadata_modified", time).build().requirement(),
    ];
    for requirement in requirements {
        let [first, second, third] = ["2.10.11", "2.11.8", "2.12.2"].map(|release| {
            let profile = SiteProfile::builder().version(release.parse().unwrap()).build();
            profile.check(&requirement).is_ok()
        });
        assert_eq!((first, second, third), (false, false, true));
        assert!(SiteProfile::unknown().check(&requirement).is_err());
    }

    let both = PackageUpdate::builder("a", &draft).resources(Resources::Keep).metadata_modified(time).build();
    let since = |argument| Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads).of_argument(argument);
    assert_eq!(both.requirement(), since("resources").and(since("metadata_modified")));
}

#[test]
fn package_revise_changes_a_dataset_that_matches() {
    for exchange in exchanges("package_revise") {
        let revise = PackageRevise::builder(sent(&exchange, "/body/match__id"))
            .matching("title", "Recorded dataset")
            .remove("notes")
            .update("title", "Revised")
            .build();
        let revised: Dataset = replayed(&revise, &exchange).read().unwrap();
        assert_whole(&revised, &exchange.response.success()["package"]);
        assert_eq!((revised.title.as_deref(), revised.notes), (Some("Revised"), None));
    }
}

#[test]
fn package_revise_reaches_one_resource_and_returns_the_fields_that_are_named() {
    /// The fields the call asks for.
    #[derive(Deserialize)]
    struct Revised {
        id: RecordId,
        resources: Vec<Value>,
    }
    for exchange in exchanges("package_revise.flattened") {
        let id = sent(&exchange, "/body/match__id");
        let resources = FieldPath::from("resources");
        let first = exchange.response.success()["package"]["resources"][0]["id"].as_str().unwrap();
        let third = ResourceDraft::builder().name("third").url("https://example.org/third.csv").build();
        let revise = PackageRevise::builder(id)
            .update(resources.item(&first[..8].into()).field("description"), "Changed by its id")
            .add_resource(third)
            .include(["id", "resources"])
            .build();
        let revised = replayed(&revise, &exchange);
        assert_eq!(revised.names().collect::<Vec<_>>(), ["id", "resources"]);
        let revised: Revised = revised.read().unwrap();
        assert_eq!((revised.id.as_str(), revised.resources.len()), (id, 3));
    }
}

#[test]
fn package_revise_uploads_a_file_for_a_resource() {
    for exchange in exchanges("package_revise.upload") {
        let csv = MediaType::new(names::TEXT, names::CSV);
        let revise = PackageRevise::builder(sent(&exchange, "/form/match__id"))
            .upload(
                FieldPath::from("resources").last(),
                Upload::new("third.csv", "a,b\n1,2\n").with_media_type(&csv),
            )
            .build();
        let revised: Dataset = replayed(&revise, &exchange).read().unwrap();
        assert_eq!(revised.resources[2].url_type, Some("upload".into()));
    }
}

#[test]
fn package_revise_of_a_dataset_that_does_not_match_says_what_differs() {
    for exchange in exchanges("package_revise.unmatched") {
        let revise = PackageRevise::builder("a").matching("title", "Another title").build();
        let error = read(&revise, &exchange).unwrap_err();
        let ActionErrorKind::Validation(errors) = &error.action_error().unwrap().kind else {
            panic!("{error:?}");
        };
        assert_eq!(errors.of(["match"]), ["title"]);
    }
}

#[test]
fn package_revise_keeps_the_order_of_what_it_keeps_and_removes() {
    let revise = PackageRevise::builder("a").keep("resources").remove("*").build();
    assert_eq!(serde_json::to_value(&revise).unwrap()["filter"], json!(["+resources", "-*"]));
}

#[test]
fn package_revise_names_the_way_to_a_field_that_is_not_one_of_the_dataset_itself() {
    let first = FieldPath::from("resources").nth(0);
    let revise = PackageRevise::builder("a")
        .keep(first.clone())
        .remove("*")
        .include([first.field("name")])
        .build();
    let written = serde_json::to_value(&revise).unwrap();
    assert_eq!(written["filter"], json!(["+resources__0", "+resources", "-resources__*", "-*"]));
    assert_eq!(
        written["include"],
        json!([
            "+package__resources__0__name",
            "+package__resources",
            "+package__resources__0",
            "-package__resources__0__*",
            "-package__resources__*",
            "-package__*"
        ])
    );
}

#[test]
fn package_revise_is_not_sent_with_a_path_that_ckan_would_cut_short() {
    let hashes = FieldPath::from("resources").all().field("hash");
    let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).build().unwrap();
    for revise in [
        PackageRevise::builder("a").remove(hashes.clone()).build(),
        PackageRevise::builder("a").keep(hashes.clone()).remove("*").build(),
        PackageRevise::builder("a").include([hashes]).build(),
    ] {
        assert!(matches!(endpoint.request(&revise), Err(RequestError::Arguments(_))));
    }
}

#[test]
fn the_calls_that_name_a_dataset_and_return_nothing_send_its_id() {
    for exchange in exchanges("package_delete") {
        replayed(&PackageDelete::builder(sent(&exchange, "/body/id")).build(), &exchange);
    }
    for exchange in exchanges("dataset_purge") {
        replayed(&DatasetPurge::builder(sent(&exchange, "/body/id")).build(), &exchange);
    }
    for exchange in exchanges("package_owner_org_update") {
        let organization = sent(&exchange, "/body/organization_id");
        replayed(&PackageOwnerOrgUpdate::builder(sent(&exchange, "/body/id"), organization).build(), &exchange);
    }
}

/// The texts in an array at a JSON pointer.
fn texts(exchange: &Exchange, pointer: &str) -> Vec<String> {
    serde_json::from_value(exchange.request.pointer(pointer).unwrap().clone()).unwrap()
}

#[test]
fn package_resource_reorder_returns_all_resources_in_their_new_order() {
    for exchange in exchanges("package_resource_reorder") {
        let named = texts(&exchange, "/body/order");
        let reorder = PackageResourceReorder::builder(sent(&exchange, "/body/id")).order(named.clone()).build();
        let reordered = replayed(&reorder, &exchange);
        assert_eq!(reordered.id.as_str(), sent(&exchange, "/body/id"));
        let order: Vec<_> = reordered.order.iter().map(RecordId::as_str).collect();
        assert_eq!((order.len(), &order[..2]), (3, &[named[0].as_str(), &named[1]][..]));
    }
}

#[test]
fn a_bulk_update_names_an_organization_and_datasets() {
    for exchange in exchanges("bulk_update_private") {
        let update = BulkUpdatePrivate::builder(sent(&exchange, "/body/org_id")).datasets(texts(&exchange, "/body/datasets"));
        replayed(&update.build(), &exchange);
    }
    for exchange in exchanges("bulk_update_public") {
        let update = BulkUpdatePublic::builder(sent(&exchange, "/body/org_id")).datasets(texts(&exchange, "/body/datasets"));
        replayed(&update.build(), &exchange);
    }
    for exchange in exchanges("bulk_update_delete") {
        let update = BulkUpdateDelete::builder(sent(&exchange, "/body/org_id")).datasets(texts(&exchange, "/body/datasets"));
        replayed(&update.build(), &exchange);
    }
}
