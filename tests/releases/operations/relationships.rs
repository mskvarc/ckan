//! Operations on relationships between datasets.

use crate::replay::{assert_whole, exchanges, read, replayed};
use ckan::{
    http::{
        ActionErrorKind,
        operation::{PackageRelationshipCreate, PackageRelationshipDelete, PackageRelationshipUpdate, PackageRelationshipsList},
    },
    model::RelationshipType,
};
use serde_json::json;

#[test]
fn package_relationships_list_lists_relationships() {
    for exchange in exchanges("package_relationships_list") {
        let relationships = replayed(&PackageRelationshipsList::builder("seeded-dataset").build(), &exchange);
        assert_eq!(relationships.len(), 1);
        assert_eq!(relationships[0].subject.as_str(), "seeded-dataset");
        assert_eq!(relationships[0].relationship_type, RelationshipType::DependsOn);
        assert_eq!(relationships[0].object.as_str(), "seeded-related-dataset");
        assert_eq!(relationships[0].comment, "Seeded");
    }
    for exchange in exchanges("package_relationships_list.narrowed") {
        let list = PackageRelationshipsList::builder("seeded-dataset")
            .id2("seeded-related-dataset")
            .rel(RelationshipType::DependsOn)
            .build();
        assert_eq!(replayed(&list, &exchange).len(), 1);
    }
}

#[test]
fn package_relationships_list_answers_with_an_error_when_there_is_none_of_a_type() {
    for exchange in exchanges("package_relationships_list.none") {
        let list = PackageRelationshipsList::builder("seeded-dataset").rel(RelationshipType::ChildOf).build();
        let error = read(&list, &exchange).unwrap_err();
        assert_eq!(error.action_error().unwrap().kind, ActionErrorKind::NotFound);
    }
}

#[test]
fn package_relationship_create_returns_the_relationship() {
    for exchange in exchanges("package_relationship_create") {
        let create = PackageRelationshipCreate::builder()
            .subject("recorded-smallest")
            .relationship_type(RelationshipType::DerivesFrom)
            .object("seeded-dataset")
            .comment("Recorded")
            .build();
        assert_whole(&replayed(&create, &exchange), exchange.response.success());
    }
}

#[test]
fn package_relationship_update_returns_the_relationship() {
    let update = |comment: &str| {
        PackageRelationshipUpdate::builder()
            .subject("recorded-smallest")
            .relationship_type(RelationshipType::DerivesFrom)
            .object("seeded-dataset")
            .comment(comment)
            .build()
    };
    for exchange in exchanges("package_relationship_update") {
        assert_whole(&replayed(&update("Recorded"), &exchange), exchange.response.success());
    }
    for exchange in exchanges("package_relationship_update.changed-comment") {
        let error = read(&update("Changed"), &exchange).unwrap_err();
        assert_eq!(error.action_error().unwrap().kind, ActionErrorKind::Internal);
    }
}

#[test]
fn package_relationship_delete_names_the_relationship() {
    for exchange in exchanges("package_relationship_delete") {
        let delete = PackageRelationshipDelete::builder()
            .subject("recorded-smallest")
            .relationship_type(RelationshipType::DerivesFrom)
            .object("seeded-dataset")
            .build();
        replayed(&delete, &exchange);
    }
}

#[test]
fn every_type_of_relationship_has_the_name_ckan_gives_it() {
    let types = [
        (RelationshipType::DependsOn, "depends_on"),
        (RelationshipType::DependencyOf, "dependency_of"),
        (RelationshipType::DerivesFrom, "derives_from"),
        (RelationshipType::HasDerivation, "has_derivation"),
        (RelationshipType::LinksTo, "links_to"),
        (RelationshipType::LinkedFrom, "linked_from"),
        (RelationshipType::ChildOf, "child_of"),
        (RelationshipType::ParentOf, "parent_of"),
    ];
    for (relationship_type, name) in types {
        assert_eq!(serde_json::to_value(relationship_type).unwrap(), json!(name));
        assert_eq!(serde_json::from_value::<RelationshipType>(json!(name)).unwrap(), relationship_type);
    }
}
