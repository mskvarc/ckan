//! What the bundled plugins' actions do besides what they're asked to do, read from the recorded answers.

use crate::differences::{all, count, results};
use serde_json::{Value, json};

/// The records of a recorded search on each release.
fn records(name: &str) -> [Value; 3] {
    results(name).map(|found| found["records"].clone())
}

#[test]
fn an_empty_filter_deletes_every_record_and_2_10_then_takes_the_resource_for_one_without_a_table() {
    assert_eq!(records("datastore_search.after-delete-of-no-record").each_ref().map(count), [4; 3]);
    assert_eq!(records("datastore_search.after-empty-filter").each_ref().map(count), [0; 3]);
    let active = results("resource_show.after-empty-filter").map(|resource| resource["datastore_active"].clone());
    assert_eq!(active, [json!(false), json!(true), json!(true)]);
}

#[test]
fn a_count_that_is_asked_for_leaves_the_old_total_in_a_search_on_2_12() {
    assert_eq!(
        results("datastore_search.after-count-now").map(|found| found["total"].clone()),
        [json!(5), json!(5), json!(4)]
    );
}

#[test]
fn equal_records_are_left_out_after_the_limit_before_2_12() {
    assert_eq!(records("datastore_search.distinct").each_ref().map(count), [1, 1, 2]);
}

#[test]
fn records_with_a_time_are_written_on_2_12_although_the_answer_is_a_page() {
    let answers = all().map(|exchanges| exchanges["datastore_upsert.include-records-with-a-time"].response.status);
    assert_eq!(answers, [200, 200, 500]);
    assert_eq!(records("datastore_search.after-include-records-with-a-time").each_ref().map(count), [1; 3]);
}

#[test]
fn json_comes_back_from_an_upsert_as_the_text_that_was_written() {
    let text = r#"{"ok": true}"#;
    let details = results("datastore_upsert.include-records-with-json").map(|written| written["records"][0]["details"].clone());
    assert_eq!(details, [json!([text, ""]), json!([text, ""]), json!({ "json": text, "extra": "" })]);
}

#[test]
fn a_field_with_a_name_that_ckan_uses_takes_the_place_of_the_records() {
    assert_eq!(records("datastore_search.clashing-names"), [json!([1]), json!([1]), json!([2])]);
    assert_eq!(
        records("datastore_search.clashing-names-as-lists"),
        [json!([[1, 1, 2]]), json!([[1, 1, 2]]), json!([[1, 1, 2]])]
    );
}

#[test]
fn activities_are_narrowed_by_type_only_where_the_action_reads_it() {
    // The first call asks for anything but changed datasets, and the second for new users.
    for name in ["organization_activity_list.excluded-types", "user_activity_list.narrowed"] {
        assert_eq!(
            results(name).map(|listed| listed[0]["activity_type"].clone()),
            ["changed package"; 3].map(Value::from)
        );
    }
}

#[test]
fn a_site_without_activity_streams_answers_with_nothing_to_a_new_activity() {
    assert_eq!(results("activity_create.turned-off"), [Value::Null, Value::Null, Value::Null]);
}

#[test]
fn a_number_of_activities_to_keep_makes_2_12_forget_the_range() {
    let [_, _, exchanges] = all();
    let left = ["before", "after"].map(|when| {
        let name = format!("package_activity_list.{when}-range-with-keep");
        count(exchanges[&name].response.result().unwrap())
    });
    assert_eq!(left, [4, 1]);
}
