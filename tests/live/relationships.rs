//! Relationships, on every test site.

use crate::site::{admin, find_in_index, sites, unused_name};
use ckan::{
    client::{Client, ReqwestTransport},
    http::ActionErrorKind,
    model::{Dataset, DatasetChanges, DatasetDraft, RelationshipType, ResourceChanges, ResourceDraft},
};
use std::cell::Cell;

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_relationship_is_created_listed_and_removed() {
    for site in sites() {
        let client = admin(&site).await;
        let (datasets, relationships) = (client.datasets(), client.relationships());
        let name = unused_name("related");
        let draft = DatasetDraft::builder().name(&*name).owner_org("seeded-organization").build().unwrap();
        datasets.create(&draft).send().await.unwrap();

        let created = relationships
            .create()
            .subject(&*name)
            .relationship_type(RelationshipType::DerivesFrom)
            .object("seeded-related-dataset")
            .comment("First")
            .send()
            .await
            .unwrap();
        assert_eq!((created.subject.as_str(), created.comment.as_str()), (&*name, "First"));

        // The other dataset has the same relationship, under the opposite type.
        let seen = relationships.list("seeded-related-dataset").id2(&*name).send().await.unwrap();
        assert_eq!((seen.len(), seen[0].relationship_type), (1, RelationshipType::HasDerivation));
        let none = relationships.list(&*name).rel(RelationshipType::ChildOf).send().await.unwrap_err();
        assert_eq!(none.kind(), Some(&ActionErrorKind::NotFound));

        // CKAN saves a comment that differs, but still answers with an error.
        let update = |comment: &'static str| {
            relationships
                .update()
                .subject(&*name)
                .relationship_type(RelationshipType::DerivesFrom)
                .object("seeded-related-dataset")
                .comment(comment)
                .send()
        };
        assert_eq!(update("Second").await.unwrap_err().kind(), Some(&ActionErrorKind::Internal));
        assert_eq!(relationships.list(&*name).send().await.unwrap()[0].comment, "Second");
        assert_eq!(update("Second").await.unwrap().comment, "Second");

        relationships
            .delete()
            .subject(&*name)
            .relationship_type(RelationshipType::DerivesFrom)
            .object("seeded-related-dataset")
            .send()
            .await
            .unwrap();
        assert_eq!(relationships.list(&*name).send().await.unwrap(), []);
        datasets.purge(&*name).send().await.unwrap();
    }
}

/// Changes a dataset in each way that starts from the search index, one after the other. `step` runs after each change,
/// with the name of its action.
async fn change(client: &Client<ReqwestTransport>, dataset: &Dataset, step: impl AsyncFn(&str)) {
    let (datasets, resources) = (client.datasets(), client.resources());
    let [first, second] = [&dataset.resources[0].id, &dataset.resources[1].id];
    let changes = DatasetChanges::builder().notes("Patched.").build().unwrap();
    datasets.patch(&dataset.id, &changes).send().await.unwrap();
    step("package_patch").await;
    datasets.revise(&dataset.id).update("notes", "Revised.").send().await.unwrap();
    step("package_revise").await;
    datasets.resource_reorder(&dataset.id).order([second]).send().await.unwrap();
    step("package_resource_reorder").await;
    let draft = ResourceDraft::builder().url("https://example.org/new.csv").build();
    resources.create(&dataset.id, &draft).send().await.unwrap();
    step("resource_create").await;
    resources.update(first, &draft).send().await.unwrap();
    step("resource_update").await;
    let changes = ResourceChanges::builder().description("Patched.").build();
    resources.patch(first, &changes).send().await.unwrap();
    step("resource_patch").await;
    resources.delete(first).send().await.unwrap();
    step("resource_delete").await;
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn every_change_that_starts_from_the_search_index_removes_a_new_relationship() {
    for site in sites() {
        let client = admin(&site).await;
        let (datasets, relationships) = (client.datasets(), client.relationships());
        let name = unused_name("lost");
        let draft = DatasetDraft::builder().name(&*name).owner_org("seeded-organization").build().unwrap();
        let link = ResourceDraft::builder().url("https://example.org/a.csv").build();
        let dataset = datasets.create(&draft).resources([link.clone(), link]).send().await.unwrap();

        // Each step gets a different object, because CKAN fails when there was a relationship before.
        let others: Vec<String> = (0..8).map(|_| unused_name("other")).collect();
        for other in &others {
            let draft = DatasetDraft::builder().name(&**other).owner_org("seeded-organization").build().unwrap();
            datasets.create(&draft).send().await.unwrap();
        }
        let unused = Cell::new(0);
        let relate = async || {
            find_in_index(&client, &name).await;
            let other = &others[unused.replace(unused.get() + 1)];
            let create = relationships.create().subject(&*name).relationship_type(RelationshipType::LinksTo);
            create.object(&**other).send().await.unwrap();
        };
        relate().await;
        change(&client, &dataset, async |action| {
            let left = relationships.list(&*name).send().await.unwrap();
            assert_eq!(left, [], "{action} on {}", site.release.name);
            relate().await;
        })
        .await;

        // An update keeps the relationship, and that's why it fails on 2.12.2.
        let updated = datasets.update(&*name, &draft).resources(dataset.resources).send().await;
        match site.release.name.as_str() {
            "2.12" => assert_eq!(updated.unwrap_err().kind(), Some(&ActionErrorKind::Internal)),
            _ => assert_eq!(updated.unwrap().relationships_as_subject.len(), 1),
        }
        assert_eq!(relationships.list(&*name).send().await.unwrap().len(), 1);
        for name in others.iter().chain([&name]) {
            datasets.purge(&**name).send().await.unwrap();
        }
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn every_change_that_starts_from_the_search_index_moves_a_dataset_back_on_2_12() {
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let name = unused_name("moved-back");
        let draft = DatasetDraft::builder().name(&*name).owner_org("seeded-organization").build().unwrap();
        let link = ResourceDraft::builder().url("https://example.org/a.csv").build();
        let dataset = datasets.create(&draft).resources([link.clone(), link]).send().await.unwrap();
        let move_away = async || {
            find_in_index(&client, &name).await;
            datasets.owner_org_update(&*name, "seeded-parent-organization").send().await.unwrap();
        };
        move_away().await;
        change(&client, &dataset, async |action| {
            let organization = datasets.show(&*name).send().await.unwrap().organization.unwrap().name;
            let is_back = organization.as_str() == "seeded-organization";
            assert_eq!(is_back, site.release.name == "2.12", "{action} on {}", site.release.name);
            move_away().await;
        })
        .await;
        datasets.purge(&*name).send().await.unwrap();
    }
}
