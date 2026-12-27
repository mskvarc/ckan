//! Operations on resource views.

use crate::replay::{Replay, assert_whole, exchanges, read, replayed, sent};
use ckan::{
    client::ClientError,
    http::{
        ActionErrorKind,
        SiteProfile,
        Unsupported,
        operation::{
            Operation,
            PackageCreateDefaultResourceViews,
            ResourceCreateDefaultResourceViews,
            ResourceViewClear,
            ResourceViewClearAll,
            ResourceViewCreate,
            ResourceViewDelete,
            ResourceViewList,
            ResourceViewReorder,
            ResourceViewShow,
            ResourceViewUpdate,
        },
    },
    model::{CkanVersion, Dataset, OtherFields, RecordId, Resource},
};
use serde::Deserialize;
use serde_json::json;

#[test]
fn resource_view_show_returns_the_configuration_with_the_view() {
    /// What a caller might read from the configuration of a table view.
    #[derive(Deserialize)]
    struct Table {
        responsive: bool,
        ellipsis_length: u32,
    }
    for exchange in exchanges("resource_view_show") {
        let view = replayed(&ResourceViewShow::builder(sent(&exchange, "/body/id")).build(), &exchange);
        assert_eq!((view.title.as_deref(), view.view_type.as_str()), (Some("Table"), "datatables_view"));
        let table: Table = view.config.read().unwrap();
        assert_eq!((table.responsive, table.ellipsis_length), (true, 40));
        assert_whole(&view, exchange.response.success());
    }
}

#[test]
fn resource_view_list_lists_views() {
    for exchange in exchanges("resource_view_list") {
        let views = replayed(&ResourceViewList::builder(sent(&exchange, "/body/id")).build(), &exchange);
        assert_whole(&views, exchange.response.success());
        assert!(views.len() >= 2);
    }
}

#[test]
fn resource_view_create_sends_the_configuration_beside_the_other_arguments() {
    for exchange in exchanges("resource_view_create") {
        let create = ResourceViewCreate::builder(sent(&exchange, "/body/resource_id"))
            .title("Recorded view")
            .description("The file as text.")
            .view_type("text_view")
            .build();
        let view = replayed(&create, &exchange);
        assert!(view.config.is_empty());
        assert_whole(&view, exchange.response.success());
    }
    for exchange in exchanges("resource_view_create.configured") {
        let create = ResourceViewCreate::builder(sent(&exchange, "/body/resource_id"))
            .title("Table")
            .view_type("datatables_view")
            .config(OtherFields::default().with("responsive", true).with("ellipsis_length", 40))
            .build();
        replayed(&create, &exchange);
    }
}

#[tokio::test]
async fn resource_view_create_with_an_id_is_refused_before_2_11() {
    for exchange in exchanges("resource_view_create.id") {
        let id = sent(&exchange, "/body/id");
        let create = ResourceViewCreate::builder(sent(&exchange, "/body/resource_id"))
            .title("Recorded view")
            .description("The file as text.")
            .view_type("text_view")
            .id(id)
            .build();
        if exchange.release == "2.10" {
            // If the release isn't known, the client asks the site, and the site's error says what's wrong.
            assert!(SiteProfile::unknown().check(&create.requirement()).is_ok());
            let error = read(&create, &exchange).unwrap_err();
            assert!(matches!(error.action_error().unwrap().kind, ActionErrorKind::Validation(_)));
            let (client, replay) = Replay::client(&exchange);
            let older = client.with_profile(SiteProfile::builder().version(CkanVersion::new(2, 10, 0)).build());
            let refused = older.send(&create).await;
            assert!(matches!(refused, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
            assert!(replay.requests().is_empty());
        } else {
            assert_eq!(replayed(&create, &exchange).id.as_str(), id);
        }
    }
}

#[test]
fn resource_view_update_returns_the_changed_view() {
    for exchange in exchanges("resource_view_update") {
        let update = ResourceViewUpdate::builder(sent(&exchange, "/body/id"))
            .title("Changed view")
            .description("Changed.")
            .build();
        let view = replayed(&update, &exchange);
        assert_eq!((view.title.as_deref(), view.description.as_deref()), (Some("Changed view"), Some("Changed.")));
    }
}

#[test]
fn resource_view_reorder_returns_all_views_in_their_new_order() {
    for exchange in exchanges("resource_view_reorder") {
        let order: Vec<RecordId> = serde_json::from_value(exchange.request["body"]["order"].clone()).unwrap();
        let reorder = ResourceViewReorder::builder(sent(&exchange, "/body/id")).order(order.clone()).build();
        let reordered = replayed(&reorder, &exchange);
        assert_eq!((reordered.id.as_str(), reordered.order), (sent(&exchange, "/body/id"), order));
    }
}

#[test]
fn resource_view_delete_returns_nothing_whatever_a_release_answers() {
    for exchange in exchanges("resource_view_delete") {
        // 2.10 answers with `null`, and later releases with the resource's id.
        assert_eq!(exchange.response.success().is_null(), exchange.release == "2.10");
        replayed(&ResourceViewDelete::builder(sent(&exchange, "/body/id")).build(), &exchange);
    }
}

#[test]
fn resource_view_clear_names_the_type_or_is_another_operation() {
    for mut exchange in exchanges("resource_view_clear") {
        replayed(&ResourceViewClear::builder("image_view").build(), &exchange);
        exchange.request["body"] = json!({});
        replayed(&ResourceViewClearAll::builder().build(), &exchange);
    }
}

#[test]
fn the_default_views_are_created_for_a_resource_or_a_dataset_as_the_site_returned_it() {
    for mut exchange in exchanges("resource_create_default_resource_views") {
        let without = exchange.request["body"].as_object_mut().unwrap().remove("create_datastore_views");
        assert_eq!(without, Some(json!(false)));
        let resource: Resource = serde_json::from_value(exchange.request["body"]["resource"].clone()).unwrap();
        let views = replayed(&ResourceCreateDefaultResourceViews::builder(&resource).build(), &exchange);
        assert_whole(&views, exchange.response.success());
        assert_eq!(views[0].resource_id, resource.id);
    }
    for mut exchange in exchanges("package_create_default_resource_views") {
        let body = exchange.request["body"].as_object_mut().unwrap();
        body.remove("create_datastore_views");
        // This dataset has no extras, but the site didn't say so.
        body["package"].as_object_mut().unwrap().entry("extras").or_insert(json!([]));
        let dataset: Dataset = serde_json::from_value(exchange.request["body"]["package"].clone()).unwrap();
        let views = replayed(&PackageCreateDefaultResourceViews::builder(&dataset).build(), &exchange);
        assert_whole(&views, exchange.response.success());
    }
}
