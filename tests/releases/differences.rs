//! What each older release makes of things a later one brought, read from the recorded answers.
//!
//! A release that refuses or fails says so. One that ignores an argument answers with a success, so those cases also
//! check that the answer isn't the one we asked for.

use crate::recorded::{Exchange, recorded};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// How a site answers something it may not know.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Reaction {
    /// It does what was asked, or doesn't say that it didn't.
    Accepts,
    /// It answers with a typed error that names what it doesn't take.
    Refuses,
    /// It answers with an internal error.
    Fails,
}

use Reaction::{Accepts, Fails, Refuses};

pub(crate) fn reaction(exchange: &Exchange) -> Reaction {
    let response = &exchange.response;
    match (response.status, response.error_kind()) {
        (200, None) => Accepts,
        (409, Some("Validation Error")) => Refuses,
        // CKAN refuses an unknown action with a bare string.
        (400, None) if response.body.is_string() => Refuses,
        (500, Some("Internal Server Error")) => Fails,
        (status, kind) => panic!("{status} {kind:?} is no reaction"),
    }
}

pub(crate) fn all() -> [BTreeMap<String, Exchange>; 3] {
    ["2.10", "2.11", "2.12"].map(recorded)
}

/// The result of the same fixture on each release.
pub(crate) fn results(name: &str) -> [Value; 3] {
    all().map(|exchanges| exchanges[name].response.result().unwrap_or_else(|| panic!("{name} is a success")).clone())
}

/// How many items an array has.
pub(crate) fn count(value: &Value) -> usize {
    value.as_array().expect("an array").len()
}

#[test]
fn older_releases_react_to_later_arguments_as_documented() {
    let expected = [
        ("datastore_search.dollar", [Accepts, Accepts, Refuses]),
        ("datastore_search.doubled-dollar", [Refuses, Refuses, Accepts]),
        ("datastore_delete.no-value", [Fails, Refuses, Accepts]),
        ("datastore_search.next-page", [Refuses, Refuses, Accepts]),
        ("datastore_search.range", [Refuses, Fails, Accepts]),
        ("datastore_search.or", [Refuses, Refuses, Accepts]),
        ("datastore_search.list-of-filters", [Refuses, Fails, Accepts]),
        ("datastore_delete.range", [Fails, Fails, Accepts]),
        ("datastore_delete.include-deleted-records", [Refuses, Refuses, Accepts]),
        ("datastore_delete.list-of-filters", [Refuses, Refuses, Refuses]),
        ("datastore_create.include-records", [Accepts, Accepts, Accepts]),
        ("datastore_create.delete-fields", [Accepts, Accepts, Accepts]),
        ("datastore_upsert.include-records", [Accepts, Accepts, Accepts]),
        ("datastore_info.resource-id", [Refuses, Accepts, Accepts]),
        ("datastore_info.fields-only", [Accepts, Accepts, Accepts]),
        ("datastore_function_create.argmode", [Accepts, Accepts, Accepts]),
        ("job_list.limit", [Accepts, Accepts, Accepts]),
        ("job_list.ids", [Accepts, Accepts, Accepts]),
        ("user_create.with-token", [Accepts, Accepts, Accepts]),
        ("user_create.id", [Accepts, Accepts, Accepts]),
        ("user_create.id-no-uuid", [Accepts, Refuses, Refuses]),
        ("package_update.without-resources", [Accepts, Accepts, Accepts]),
        ("package_create.id", [Accepts, Accepts, Accepts]),
        ("package_create.id-no-uuid", [Accepts, Refuses, Refuses]),
        ("package_create.id-by-editor", [Refuses, Refuses, Refuses]),
        ("package_create.extra-id", [Accepts, Accepts, Accepts]),
        ("package_create.extra-id-by-editor", [Accepts, Accepts, Refuses]),
        ("organization_patch.extra-id", [Accepts, Accepts, Accepts]),
        ("organization_patch.extra-id-by-admin", [Accepts, Accepts, Refuses]),
        ("organization_create.id-no-uuid", [Accepts, Refuses, Refuses]),
        ("organization_show.member-count", [Accepts, Accepts, Accepts]),
        ("organization_list_for_user.member-count", [Accepts, Accepts, Accepts]),
        ("group_create.id-no-uuid", [Accepts, Refuses, Refuses]),
        ("group_show.member-count", [Accepts, Accepts, Accepts]),
        ("group_list_authz.counts", [Accepts, Accepts, Accepts]),
        ("group_list_authz.no-dataset-count", [Accepts, Accepts, Accepts]),
        ("group_create.id-by-user", [Accepts, Refuses, Refuses]),
        ("organization_create.id-by-user", [Accepts, Refuses, Refuses]),
        ("group_update.without-lists", [Accepts, Accepts, Accepts]),
        ("organization_update.without-lists", [Accepts, Accepts, Accepts]),
        ("group_patch.no-extras", [Accepts, Accepts, Accepts]),
        ("organization_patch.no-extras", [Accepts, Accepts, Accepts]),
        ("user_patch.name", [Refuses, Accepts, Accepts]),
        ("follow_dataset.again", [Refuses, Accepts, Accepts]),
        ("follow_group.again", [Refuses, Accepts, Accepts]),
        ("follow_user.again", [Refuses, Accepts, Accepts]),
        ("api_token_create.expiring", [Accepts, Accepts, Accepts]),
        ("api_token_create.without-lifetime", [Refuses, Refuses, Refuses]),
        ("group_delete.organization", [Accepts, Accepts, Accepts]),
        ("group_purge.organization", [Accepts, Accepts, Accepts]),
        ("organization_delete.with-dataset", [Refuses, Refuses, Refuses]),
        ("organization_purge.with-dataset", [Refuses, Refuses, Refuses]),
        ("package_patch.after-group-delete", [Accepts, Accepts, Accepts]),
        ("package_patch.after-group-purge", [Refuses, Refuses, Refuses]),
        ("user_list.names-by-dataset-count", [Fails, Fails, Fails]),
        ("activity_create.permission-labels", [Accepts, Accepts, Accepts]),
        ("resource_view_create.id", [Refuses, Accepts, Accepts]),
        ("resource_view_create.id-by-editor", [Refuses, Refuses, Refuses]),
        ("datastore_upsert.background-count", [Accepts, Accepts, Accepts]),
        ("config_option_update.homepage-style", [Accepts, Refuses, Refuses]),
        ("config_option_update.upload", [Refuses, Refuses, Accepts]),
        ("resource_update.replaced-upload", [Accepts, Accepts, Refuses]),
        ("resource_patch.replaced-upload", [Accepts, Accepts, Refuses]),
        ("package_revise.replaced-upload", [Accepts, Accepts, Refuses]),
        ("package_create.relationships", [Accepts, Accepts, Fails]),
        ("package_update.related", [Accepts, Accepts, Fails]),
        ("package_relationship_create.again", [Fails, Fails, Fails]),
    ];
    let releases = all();
    for (name, reactions) in expected {
        let found = releases.each_ref().map(|exchanges| reaction(&exchanges[name]));
        assert_eq!(found, reactions, "{name}");
    }
}

#[test]
fn only_the_datastore_search_and_delete_actions_refuse_an_argument_they_do_not_know() {
    for exchanges in all() {
        assert_eq!(reaction(&exchanges["datastore_search.unknown-argument"]), Refuses);
        assert_eq!(reaction(&exchanges["datastore_delete.unknown-argument"]), Refuses);
        assert_eq!(reaction(&exchanges["datastore_create.unknown-argument"]), Accepts);
        assert_eq!(reaction(&exchanges["datastore_upsert.unknown-argument"]), Accepts);
        assert_eq!(reaction(&exchanges["package_list.unknown-argument"]), Accepts);
    }
}

#[test]
fn a_release_refuses_an_action_it_does_not_have() {
    let [first, second, _] = all();
    for exchanges in [first, second] {
        assert_eq!(reaction(&exchanges["file_show.older-site"]), Refuses);
        assert_eq!(reaction(&exchanges["activity_delete.no-criteria"]), Refuses);
    }
}

#[test]
fn records_delete_exists_from_2_11_and_ignores_the_later_argument_there() {
    let [first, second, third] = all();
    assert!(!first.contains_key("datastore_records_delete"));
    let asked = "datastore_records_delete.include-deleted-records";
    assert_eq!(second[asked].response.result().unwrap().get("deleted_records"), None);
    assert_eq!(count(&third[asked].response.result().unwrap()["deleted_records"]), 1);
}

#[test]
fn a_range_delete_fails_on_2_11_and_deletes_nothing() {
    let [_, second, third] = all();
    assert_eq!(reaction(&second["datastore_records_delete.range"]), Fails);
    let stations = |exchanges: &BTreeMap<String, Exchange>| {
        let result = exchanges["datastore_search.after-range-delete"].response.result().unwrap().clone();
        result["records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|record| record["station"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(stations(&second), ["East", "West"]);
    assert_eq!(stations(&third), ["East"]);
}

#[test]
fn delete_fields_removes_the_field_from_2_11_and_is_ignored_on_2_10() {
    let has_field =
        results("datastore_search.after-delete-fields").map(|result| result["fields"].as_array().unwrap().iter().any(|field| field["id"] == "added"));
    assert_eq!(has_field, [true, false, false]);
}

#[test]
fn a_create_returns_its_records_only_on_2_12_and_only_when_asked() {
    assert_eq!(results("datastore_create").map(|result| result.get("records").is_some()), [false; 3]);
    let asked = results("datastore_create.include-records").map(|result| result.get("records").is_some());
    assert_eq!(asked, [false, false, true]);
}

#[test]
fn an_upsert_returns_its_records_always_before_2_12_and_then_only_when_asked() {
    assert_eq!(results("datastore_upsert").map(|result| result.get("records").is_some()), [true, true, false]);
    assert_eq!(
        results("datastore_upsert.include-records").map(|result| result.get("records").is_some()),
        [true; 3]
    );
}

#[test]
fn datastore_info_returns_everything_before_2_12_whatever_is_asked() {
    assert_eq!(
        results("datastore_info.fields-only").map(|result| result.get("meta").is_some()),
        [true, true, false]
    );
}

#[test]
fn running_the_triggers_changes_no_record_on_2_12() {
    let counts = results("datastore_search.after-run-triggers").map(|result| result["records"][0]["count"].clone());
    // The trigger adds one when a record is inserted, and another one when the triggers run.
    assert_eq!(counts, [json!(3), json!(3), json!(2)]);
}

#[test]
fn a_job_list_is_limited_and_reduced_to_ids_only_on_2_12() {
    assert_eq!(results("job_list.limit").map(|jobs| count(&jobs)), [3, 3, 1]);
    assert_eq!(results("job_list.ids").map(|jobs| jobs[0].is_string()), [false, false, true]);
}

#[test]
fn a_new_user_gets_a_token_only_from_2_11_and_an_existing_one_never() {
    let has_token = |name: &str| results(name).map(|user| user.get("token").is_some());
    assert_eq!(has_token("user_create.with-token"), [false, true, true]);
    assert_eq!(has_token("user_update.with-token"), [false; 3]);
    assert_eq!(has_token("user_patch.with-token"), [false; 3]);
}

#[test]
fn an_update_of_a_group_without_its_lists_removes_the_users_and_the_parents_before_2_12_and_the_extras_from_then_on() {
    for kind in ["group", "organization"] {
        let left = |list: &str| results(&format!("{kind}_update.without-lists")).map(|record| count(&record[list]));
        assert_eq!((left("users"), left("groups"), left("extras")), ([0, 0, 1], [0, 0, 1], [1, 1, 0]), "{kind}");
    }
}

#[test]
fn an_empty_list_removes_the_extras_of_a_group_only_on_2_12_and_a_deleted_extra_only_before() {
    for kind in ["group", "organization"] {
        let left = |case: &str| results(&format!("{kind}_patch.{case}")).map(|record| count(&record["extras"]));
        assert_eq!((left("no-extras"), left("deleted-extra")), ([1, 1, 0], [0, 0, 1]), "{kind}");
    }
}

#[test]
fn a_group_that_is_deleted_by_its_id_is_still_shown_in_a_dataset_on_2_12() {
    let shown = |by: &str| results(&format!("package_show.after-group-delete-by-{by}")).map(|dataset| count(&dataset["groups"]));
    assert_eq!((shown("id"), shown("name")), ([0, 0, 1], [1, 1, 1]));
}

#[test]
fn clearing_the_upload_of_a_group_does_nothing() {
    for kind in ["group", "organization"] {
        for record in results(&format!("{kind}_patch.clear-upload")) {
            assert!(record["image_url"].as_str().unwrap().ends_with("logo.png"), "{kind}");
        }
    }
}

#[test]
fn members_are_counted_on_request_from_2_11() {
    for name in ["group_show", "organization_show"] {
        assert_eq!(results(name).map(|group| group.get("member_count").is_some()), [false; 3], "{name}");
        let counted = results(&format!("{name}.member-count"));
        let members = counted.each_ref().map(|group| json!(count(&group["users"])));
        assert_eq!(
            counted.map(|group| group.get("member_count").cloned()),
            [None, Some(members[1].clone()), Some(members[2].clone())]
        );
    }
    for name in ["group_list_authz.counts", "organization_list_for_user.member-count"] {
        assert_eq!(results(name).map(|groups| groups[0]["member_count"].is_u64()), [false, true, true], "{name}");
    }
}

#[test]
fn the_groups_a_user_may_edit_come_with_a_dataset_count_always_on_2_10_and_then_only_when_asked() {
    let counted = |name: &str| results(name).map(|groups| groups[0].get("package_count").is_some());
    assert_eq!(counted("group_list_authz"), [true, false, false]);
    assert_eq!(counted("group_list_authz.no-dataset-count"), [true, false, false]);
    assert_eq!(counted("group_list_authz.counts"), [true; 3]);
}

#[test]
fn the_time_of_change_is_taken_only_on_2_12_and_only_from_a_sysadmin() {
    let sent = [
        ("package_create", "2020-01-01T00:00:00"),
        ("package_update", "2020-01-02T00:00:00"),
        ("package_patch", "2020-01-03T00:00:00"),
    ];
    let taken = |name: &str, time: &str| results(name).map(|dataset| dataset["metadata_modified"] == time);
    for (action, time) in sent {
        assert_eq!(taken(&format!("{action}.metadata-modified"), time), [false, false, true], "{action}");
        assert_eq!(taken(&format!("{action}.metadata-modified-by-editor"), time), [false; 3], "{action}");
    }
    let revised = |name: &str| results(name).map(|answer| answer["package"]["metadata_modified"] == "2020-01-04T00:00:00");
    assert_eq!(revised("package_revise.metadata-modified"), [false, false, true]);
    assert_eq!(revised("package_revise.metadata-modified-by-editor"), [false; 3]);
}

#[test]
fn an_activity_keeps_the_labels_it_was_given_from_2_11() {
    let labels = results("activity_create.permission-labels").map(|activity| activity.get("permission_labels").cloned());
    assert_eq!(labels, [None, Some(json!(["public"])), Some(json!(["public"]))]);
}

#[test]
fn an_id_the_caller_sets_is_the_id_of_the_record() {
    let [first, second, third] = all();
    let honoured = |exchanges: &BTreeMap<String, Exchange>, name: &str| {
        let exchange = &exchanges[name];
        exchange.request["body"]["id"].is_string() && exchange.response.result().unwrap()["id"] == exchange.request["body"]["id"]
    };
    for exchanges in [&first, &second, &third] {
        for name in ["package_create.id", "group_create.id", "organization_create.id", "user_create.id"] {
            assert!(honoured(exchanges, name), "{name}");
        }
    }
    assert!(honoured(&second, "resource_view_create.id"));
    assert!(honoured(&third, "resource_view_create.id"));
}

#[test]
fn an_extra_gets_an_id_of_its_own_whatever_a_sysadmin_sends() {
    let [first, second, third] = all();
    for exchanges in [&first, &second] {
        let exchange = &exchanges["organization_patch.extra-id"];
        let (sent, kept) = (
            &exchange.request["body"]["extras"][0]["id"],
            &exchange.response.result().unwrap()["extras"][0]["id"],
        );
        assert!(sent.is_string() && kept.is_string());
        assert_ne!(sent, kept);
    }
    assert_eq!(
        third["organization_patch.extra-id"].response.result().unwrap()["extras"],
        json!([{ "key": "region", "value": "north" }])
    );
}

#[test]
fn a_count_in_the_background_is_read_as_no_count_before_2_12() {
    let read = results("datastore_upsert.background-count").map(|result| result["calculate_record_count"].clone());
    assert_eq!(read, [json!(false), json!(false), json!("background")]);
}

#[test]
fn an_update_without_groups_removes_them_before_2_12_and_one_without_tags_or_extras_on_every_release() {
    let results = results("package_update.without-groups");
    assert_eq!(results.each_ref().map(|dataset| count(&dataset["groups"])), [0, 0, 1]);
    for dataset in results {
        assert_eq!((count(&dataset["tags"]), count(&dataset["extras"])), (0, 0));
    }
}

#[test]
fn an_empty_text_clears_every_field_of_a_resource_and_null_does_not() {
    let kept = ["name", "format", "hash", "size", "url_type", "cache_url", "cache_last_updated", "last_modified"];
    let cleared = ["description", "mimetype", "mimetype_inner", "resource_type"];
    for resource in results("resource_patch.null") {
        assert!(kept.iter().all(|name| !resource[name].is_null() && resource[name] != ""), "{resource}");
        assert!(cleared.iter().all(|name| resource[name].is_null()), "{resource}");
    }
    for resource in results("resource_patch.empty") {
        let is_empty = |name: &&str| resource[*name].is_null() || resource[*name] == "";
        assert!(kept.iter().chain(&cleared).all(is_empty), "{resource}");
    }
}

#[test]
fn an_update_without_resources_removes_them_before_2_12() {
    assert_eq!(
        results("package_update.without-resources").map(|dataset| count(&dataset["resources"])),
        [0, 0, 1]
    );
}

#[test]
fn a_patch_without_resources_keeps_them_and_one_with_an_empty_list_removes_them() {
    assert_eq!(results("package_patch.without-resources").map(|dataset| count(&dataset["resources"])), [2; 3]);
    assert_eq!(results("package_patch.no-resources").map(|dataset| count(&dataset["resources"])), [0; 3]);
}

#[test]
fn an_update_that_changes_nothing_moves_the_time_of_change_before_2_12() {
    let before = results("package_update").map(|dataset| dataset["metadata_modified"].clone());
    let after = results("package_update.unchanged").map(|dataset| dataset["metadata_modified"].clone());
    let moved: Vec<bool> = before.iter().zip(&after).map(|(before, after)| before != after).collect();
    assert_eq!(moved, [true, true, false]);
}

#[test]
fn only_2_12_names_the_changed_entities_and_only_for_an_update_that_changes_something() {
    let named = |name: &str| all().map(|exchanges| exchanges[name].response.body.get("changed_entities").is_some());
    assert_eq!(named("package_update"), [false, false, true]);
    assert_eq!(named("package_update.unchanged"), [false; 3]);
    assert_eq!(named("package_create"), [false; 3]);
}

#[test]
fn a_dataset_moved_by_its_owner_action_is_still_shown_in_the_old_organization_on_2_12() {
    let owners = results("package_show.after-owner-org-update").map(|dataset| dataset["organization"]["name"].clone());
    assert_eq!(owners, ["seeded-parent-organization", "seeded-parent-organization", "seeded-organization"]);
}

#[test]
fn a_change_of_either_dataset_or_of_a_resource_removes_a_new_relationship_and_an_update_does_not() {
    assert_eq!(results("package_relationships_list.after-patch-of-object").each_ref().map(count), [0; 3]);
    assert_eq!(results("package_relationships_list.after-resource-create").each_ref().map(count), [0; 3]);
    assert_eq!(results("package_relationships_list.after-update").each_ref().map(count), [1; 3]);
    let shown = results("package_show.after-update-of-related").map(|dataset| count(&dataset["relationships_as_subject"]));
    assert_eq!(shown, [1, 1, 0]);
}

#[test]
fn a_patch_right_after_a_relationship_is_made_removes_the_relationship() {
    assert_eq!(
        results("package_show.after-relationship").map(|dataset| count(&dataset["relationships_as_subject"])),
        [0; 3]
    );
    assert_eq!(
        results("package_relationships_list.after-patch").map(|relationships| count(&relationships)),
        [0; 3]
    );
}

#[test]
fn a_changed_comment_of_a_relationship_is_saved_although_the_answer_is_an_error() {
    for exchanges in all() {
        assert_eq!(reaction(&exchanges["package_relationship_update.changed-comment"]), Fails);
    }
    let comments = results("package_relationships_list.after-changed-comment").map(|relationships| relationships[0]["comment"].clone());
    assert_eq!(comments, [json!("Changed"), json!("Changed"), json!("Changed")]);
}
