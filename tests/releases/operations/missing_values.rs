//! Answers with empty or odd fields, where nearly every record has a value.

use crate::replay::{exchanges, read, replayed, sent};
use ckan::{
    http::operation::{
        PackagePatch,
        PackageRelationshipCreate,
        PackageRelationshipsList,
        PackageSearch,
        PackageShow,
        ResourcePatch,
        ResourceSearch,
        ResourceShow,
    },
    model::{Dataset, DatasetChanges, RelationshipType, Resource, ResourceChanges, ResourceDraft, Visibility},
    query::solr::Query,
};

/// Checks the fields that an old database leaves empty, in a dataset and in its resource.
fn assert_is_of_an_old_database(dataset: &Dataset) {
    let organization = dataset.organization.as_ref().unwrap();
    assert_eq!((&organization.title, organization.created, &organization.approval_status), (&None, None, &None));
    assert!(!organization.is_organization);
    let resource = &dataset.resources[0];
    assert_eq!((resource.format.as_str(), resource.hash.as_str()), ("", ""));
    assert_eq!((resource.position, resource.created, resource.metadata_modified), (None, None, None));
    // CKAN's search index has such a dataset among the public ones.
    assert_eq!(dataset.visibility, Visibility::Public);
}

#[test]
fn a_dataset_of_an_old_database_is_read_with_its_fields_empty() {
    for exchange in exchanges("package_show.old-database") {
        let dataset = replayed(&PackageShow::builder("recorded-old").build(), &exchange);
        assert_is_of_an_old_database(&dataset);
        // In a 2.12 database, an extra always has a text.
        assert_eq!(dataset.extras[0].value, if exchange.release == "2.12" { "a" } else { "" });
    }
    for exchange in exchanges("package_show.old-database-not-indexed") {
        let dataset = replayed(&PackageShow::builder("recorded-old").build(), &exchange);
        assert_is_of_an_old_database(&dataset);
        assert_eq!((dataset.state, dataset.metadata_created), (None, None));
    }
}

#[test]
fn a_page_of_a_search_is_read_although_a_dataset_of_an_old_database_is_on_it() {
    let search = || PackageSearch::builder().fq_list([Query::verbatim("name:recorded-old")]);
    for exchange in exchanges("package_search.old-database") {
        assert_is_of_an_old_database(&replayed(&search().build(), &exchange).results[0]);
    }
    for exchange in exchanges("package_search.old-database-default-schema") {
        assert_is_of_an_old_database(&replayed(&search().use_default_schema().build(), &exchange).results[0]);
    }
}

#[test]
fn an_extra_without_a_value_is_dropped_before_2_12_and_empty_from_then_on() {
    let changes = DatasetChanges::builder().extras([("empty", "")]).build().unwrap();
    for exchange in exchanges("package_patch.null-extra") {
        // The crate writes a text where the recorded call has `null`.
        let patch = PackagePatch::builder(sent(&exchange, "/body/id"), &changes).build();
        let extras = read(&patch, &exchange).unwrap().result.extras;
        assert_eq!(extras, if exchange.release == "2.12" { vec![("empty", "").into()] } else { Vec::new() });
    }
}

#[test]
fn a_resource_of_an_old_database_is_read_with_its_fields_empty() {
    let assert_is_empty = |resource: &Resource| {
        assert_eq!((resource.format.as_str(), resource.hash.as_str()), ("", ""));
        assert_eq!((resource.position, resource.created, resource.metadata_modified), (None, None, None));
    };
    for exchange in exchanges("resource_show.old-database") {
        assert_is_empty(&replayed(&ResourceShow::builder(sent(&exchange, "/body/id")).build(), &exchange));
    }
    for exchange in exchanges("resource_search.old-database") {
        let search = ResourceSearch::builder([("name", "recorded-old-resource")]).build();
        assert_is_empty(&read(&search, &exchange).unwrap().result.results[0]);
    }
}

#[test]
fn a_size_below_zero_is_read_and_not_sent_back() {
    for exchange in exchanges("resource_patch.negative-size") {
        let unchanged = ResourceChanges::builder().build();
        let patch = ResourcePatch::builder(sent(&exchange, "/body/id"), &unchanged).build();
        let resource = read(&patch, &exchange).unwrap().result;
        assert_eq!(resource.size, Some(-1));
        // An update keeps the size if you don't give one.
        assert_eq!(serde_json::to_value(ResourceDraft::from(resource)).unwrap().get("size"), None);
    }
}

#[test]
fn a_relationship_without_a_comment_has_an_empty_one() {
    for exchange in exchanges("package_relationship_create.null-comment") {
        let create = PackageRelationshipCreate::builder()
            .subject("recorded-odd")
            .relationship_type(RelationshipType::LinksTo)
            .object("recorded-odd-other")
            .build();
        // The crate leaves out a comment that isn't set, while the recorded call has `null`.
        assert_eq!(read(&create, &exchange).unwrap().result.comment, "");
    }
    for exchange in exchanges("package_relationships_list.null-comment") {
        let list = PackageRelationshipsList::builder("recorded-odd").build();
        assert_eq!(replayed(&list, &exchange)[0].comment, "");
    }
}
