//! Resource views, on every test site.

use crate::site::{AnyAction, admin, sites, unused_name};
use ckan::{
    client::ClientError,
    http::{ActionErrorKind, Unsupported},
    model::{DatasetDraft, OtherFields, ResourceDraft, ResourceView},
};
use serde::Deserialize;
use serde_json::json;
use std::{collections::BTreeMap, slice};

/// The configuration of a view that only shows some of the rows.
#[derive(Deserialize)]
struct Filtered {
    filters: BTreeMap<String, Vec<String>>,
}

/// The titles of views, in order.
fn titles(views: &[ResourceView]) -> Vec<&str> {
    views.iter().filter_map(|view| view.title.as_deref()).collect()
}

// This is a single test because at the end it removes the views of the whole site, even those of another test.
#[tokio::test]
#[ignore = "needs the test sites"]
async fn views_are_created_changed_reordered_and_removed() {
    for site in sites() {
        let client = admin(&site).await;
        let (datasets, views) = (client.datasets(), client.resource_views());
        let name = unused_name("viewed");
        let draft = DatasetDraft::builder().name(&*name).owner_org("seeded-organization").build().unwrap();
        let table = ResourceDraft::builder().name("table").url("https://example.org/a.csv").build();
        let picture = ResourceDraft::builder().name("picture").url("https://example.org/a.png").format("PNG").build();
        let dataset = datasets.create(&draft).resources([table, picture]).send().await.unwrap();
        let [table, picture] = &dataset.resources[..] else {
            panic!("the dataset has two resources");
        };

        let text = views
            .create(&table.id)
            .title("Text")
            .description("As text.")
            .view_type("text_view")
            .send()
            .await
            .unwrap();
        let config = OtherFields::default().with("responsive", true).with("ellipsis_length", 40);
        let rows = views
            .create(&table.id)
            .title("Rows")
            .view_type("datatables_view")
            .config(config)
            .send()
            .await
            .unwrap();
        assert_eq!((&rows.package_id, rows.config.names().any(|name| name == "responsive")), (&dataset.id, true));
        assert_eq!(views.show(&rows.id).send().await.unwrap(), rows);

        // A view keeps whatever an update doesn't name, except its configuration.
        let updated = views.update(&rows.id).description("All rows.").send().await.unwrap();
        assert_eq!((updated.title.as_deref(), updated.description.as_deref()), (Some("Rows"), Some("All rows.")));
        assert_ne!(updated.config, rows.config);

        // CKAN makes a view's filters from two lists, and takes a text for a list with one item.
        let filtered = OtherFields::default().with("filter_fields", "station").with("filter_values", "Sever");
        let create = views.create(&table.id).title("Filtered").view_type("datatables_view").config(filtered.clone());
        let created = create.send().await.unwrap();
        let updated = views.update(&rows.id).title("Rows").config(filtered).send().await.unwrap();
        for view in [&created, &updated] {
            let config: Filtered = view.config.read().unwrap();
            assert_eq!(config.filters, BTreeMap::from([("station".to_owned(), vec!["Sever".to_owned()])]));
        }
        views.delete(&created.id).send().await.unwrap();
        let one_sided = OtherFields::default().with("filter_fields", "station");
        let refused = views.update(&rows.id).title("Rows").config(one_sided).send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Internal), "{}", site.release.name);

        let order = views.reorder(&table.id).order([&rows.id]).send().await.unwrap();
        assert_eq!((order.id, order.order), (table.id.clone(), vec![rows.id.clone(), text.id.clone()]));
        assert_eq!(titles(&views.list(&table.id).send().await.unwrap()), ["Rows", "Text"]);
        views.delete(&text.id).send().await.unwrap();
        assert_eq!(titles(&views.list(&table.id).send().await.unwrap()), ["Rows"]);

        let chosen = "1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4";
        let with_id = views.create(&table.id).title("Chosen").view_type("text_view").id(chosen).send().await;
        if site.release.name == "2.10" {
            assert!(matches!(with_id, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        } else {
            assert_eq!(with_id.unwrap().id.as_str(), chosen);
        }

        // CKAN created the picture's view together with the resource.
        let usual = views.list(&picture.id).send().await.unwrap();
        assert_eq!(usual[0].view_type.as_str(), "image_view");
        views.clear("image_view").send().await.unwrap();
        assert_eq!(views.list(&picture.id).send().await.unwrap(), []);
        assert_ne!(views.list(&table.id).send().await.unwrap(), []);
        let created = views.resource_create_default(picture).package(&dataset).send().await.unwrap();
        assert_eq!(created[0].resource_id, picture.id);
        views.clear("image_view").send().await.unwrap();
        let created = views.package_create_default(&dataset).send().await.unwrap();
        assert!(created.iter().any(|view| view.resource_id == picture.id));

        // CKAN creates a view that needs a DataStore table only when you ask for it, and only for a table.
        assert_eq!(views.package_create_default(&dataset).create_datastore_views().send().await.unwrap(), []);
        let rows = json!({ "resource": { "package_id": name, "name": "rows" }, "fields": [{ "id": "a", "type": "text" }] });
        client.send(&AnyAction::new("datastore_create", rows)).await.unwrap();
        let dataset = datasets.show(&*name).send().await.unwrap();
        let rows = &dataset.resources[2];
        assert_eq!(views.resource_create_default(rows).send().await.unwrap(), []);
        let created = views.resource_create_default(rows).create_datastore_views().send().await.unwrap();
        assert_eq!((created.len(), created[0].view_type.as_str()), (1, "datatables_view"));
        views.delete(&created[0].id).send().await.unwrap();
        let created = views.package_create_default(&dataset).create_datastore_views().send().await.unwrap();
        assert_eq!((created.len(), &created[0].resource_id), (1, &rows.id));

        views.clear_all().send().await.unwrap();
        for resource in [table, picture] {
            assert_eq!(views.list(&resource.id).send().await.unwrap(), []);
        }
        datasets.purge(&dataset.id).send().await.unwrap();

        // The seeded view was removed along with the others.
        let (_, file) = site.resources().find(|(name, _)| *name == "file").unwrap();
        let seeded = views.create(file).title("Seeded view").description("The file as text.").view_type("text_view");
        let seeded = seeded.send().await.unwrap();
        assert_eq!(views.list(file).send().await.unwrap(), slice::from_ref(&seeded));
    }
}
