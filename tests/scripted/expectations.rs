use crate::site::{ADDRESS, client, endpoint, json, script, try_script};
use ckan::{
    client::{Client, ClientError},
    http::{
        ApiEndpoint,
        RequestError,
        ResponseError,
        operation::{JobList, PackageDelete, PackageList, PackageSearch},
    },
    scripted::{Answer, Calls, Expectation, Script, ScriptError, Strictness},
};
use serde_json::json;
use std::{iter, sync::Arc};

/// An answer to `package_list` with one name.
fn name(name: &str) -> Answer {
    Answer::result(json(&json!([name])))
}

/// The only name the site lists now.
async fn listed(client: &Client<&Script>) -> String {
    client.datasets().list().send().await.unwrap().remove(0).to_string()
}

#[tokio::test]
async fn answers_are_given_in_turn_and_the_last_one_again_and_again() {
    let list = PackageList::builder().build();
    let script = script([Expectation::of(&list).answer(name("a")).then(name("b")).then(name("c"))]);
    let client = client(&script);
    let mut names = Vec::new();
    for _ in 0..5 {
        names.push(listed(&client).await);
    }
    assert_eq!(names, ["a", "b", "c", "c", "c"]);
    script.verify().unwrap();
}

#[tokio::test]
async fn a_call_goes_to_the_first_expectation_that_it_matches_and_that_has_a_call_left() {
    let list = PackageList::builder().build();
    let limited = PackageList::builder().limit(5).build();
    let script = script([
        Expectation::of(&limited).answer(name("limited")),
        Expectation::of(&list).answer(name("once")).calls(Calls::Exactly(1)),
        Expectation::of(&list).answer(name("later")).calls(Calls::Any),
    ]);
    let client = client(&script);
    assert_eq!(
        [listed(&client).await, listed(&client).await, listed(&client).await],
        ["once", "later", "later"]
    );
    let limited = client.datasets().list().limit(5).send().await.unwrap();
    assert_eq!(limited[0].as_str(), "limited");
    script.verify().unwrap();
}

#[tokio::test]
async fn a_call_can_have_more_arguments_than_a_partial_expectation_and_not_than_an_exact_one() {
    let limited = PackageList::builder().limit(5).build();
    for (strictness, more, other) in [(Strictness::Partial, true, false), (Strictness::Exact, false, false)] {
        let script = script([Expectation::of(&limited).answer(name("a")).strictness(strictness)]);
        let client = client(&script);
        let datasets = client.datasets();
        assert!(datasets.list().limit(5).send().await.is_ok(), "{strictness:?}");
        assert_eq!(datasets.list().limit(5).offset(1).send().await.is_ok(), more, "{strictness:?}");
        assert_eq!(datasets.list().limit(6).send().await.is_ok(), other, "{strictness:?}");
        assert!(datasets.list().send().await.is_err(), "{strictness:?}");
    }
}

#[tokio::test]
async fn what_went_otherwise_is_reported_line_by_line() {
    let list = PackageList::builder().build();
    let delete = PackageDelete::builder("rivers").build();
    let script = script([
        Expectation::of(&list).answer(name("a")).calls(Calls::Exactly(2)),
        Expectation::of(&delete).answer(Answer::done()),
    ]);
    let client = client(&script);
    listed(&client).await;
    let refused = client.datasets().delete("lakes").send().await.unwrap_err();
    let ClientError::Response(ResponseError::BadRequest { message, .. }) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(message, "Bad request - the script does not expect this request");
    let unmet = script.verify().unwrap_err();
    assert_eq!(
        unmet.to_string(),
        concat!(
            "the site was not used as scripted\n",
            "  expectation 0, POST https://data.example.org/portal/api/3/action/package_list, is called 2 times, ",
            "and was called 1 times\n",
            "  expectation 1, POST https://data.example.org/portal/api/3/action/package_delete, is called at least once, ",
            "and was called 0 times\n",
            "  POST https://data.example.org/portal/api/3/action/package_delete met no expectation",
        )
    );
    assert_eq!((unmet.expectations[1].index, unmet.requests.len()), (1, 1));
}

#[tokio::test]
async fn a_script_keeps_each_request_as_it_was_sent() {
    let list = PackageList::builder().build();
    let script = script([Expectation::of(&list).answer(name("a"))]);
    let client = client(&script).with_token("eyJhbGciOiJIUzI1NiJ9.e30.x".parse().unwrap());
    client.datasets().list().limit(5).send().await.unwrap();
    client.datasets().delete("a").send().await.unwrap_err();
    let received = script.received();
    let paths: Vec<_> = received.iter().map(|request| request.uri().path()).collect();
    assert_eq!(paths, ["/portal/api/3/action/package_list", "/portal/api/3/action/package_delete"]);
    assert_eq!(received[0].headers()["authorization"], "eyJhbGciOiJIUzI1NiJ9.e30.x");
    assert_eq!(received[0].body(), r#"{"limit":5}"#);
}

#[tokio::test]
async fn a_walk_through_pages_is_scripted_page_by_page() {
    let page = |names: &[&str]| {
        let results: Vec<_> = names.iter().map(|name| dataset(name)).collect();
        Answer::result(json(&json!({ "count": 3, "sort": "id asc", "results": results, "search_facets": {} })))
    };
    let second = PackageSearch::builder().start(2).build();
    let first = PackageSearch::builder().rows(2).build();
    let script = script([
        Expectation::of(&second).answer(page(&["c"])).calls(Calls::Exactly(1)),
        Expectation::of(&first).answer(page(&["a", "b"])).calls(Calls::Exactly(1)),
    ]);
    let found = client(&script).datasets().search().rows(2).pages().try_collect().await.unwrap();
    assert_eq!(found.iter().map(|dataset| dataset.name.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
    script.verify().unwrap();
}

/// A dataset as a site returns it.
fn dataset(name: &str) -> serde_json::Value {
    json!({
        "id": name, "name": name, "isopen": false, "private": false, "state": "active", "type": "dataset",
        "metadata_created": "2025-01-01T00:00:00", "metadata_modified": "2025-01-01T00:00:00", "num_resources": 0, "num_tags": 0,
    })
}

#[test]
fn a_result_that_the_operation_cannot_read_is_an_error_of_the_script() {
    let list = PackageList::builder().build();
    let refused = try_script([
        Expectation::of(&list).answer(name("a")),
        Expectation::of(&list).answer(name("a")).then(Answer::result("a")),
    ]);
    assert!(matches!(refused, Err(ScriptError::Result { index: 1, .. })));
}

#[test]
fn a_call_that_the_site_does_not_support_is_an_error_of_the_script() {
    let limited = JobList::builder().limit(5).build();
    let unknown = ApiEndpoint::builder().base_url(ADDRESS.parse().unwrap()).build().unwrap();
    let expectation = || Expectation::of(&limited).answer(Answer::result(json(&json!([]))));
    let refused = Script::builder().endpoint(unknown).expectation(expectation()).build();
    let Err(ScriptError::Request { index: 0, source }) = refused else {
        panic!("{refused:?}");
    };
    assert!(matches!(source, RequestError::Unsupported(_)));
    assert!(Script::builder().endpoint(endpoint()).expectation(expectation()).build().is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn calls_at_the_same_time_each_take_an_answer_of_their_own() {
    let list = PackageList::builder().build();
    let names: Vec<String> = (0..50).map(|number| format!("dataset-{number}")).collect();
    let expectation = Expectation::of(&list).answer(name(&names[0])).calls(Calls::Exactly(50));
    let script = Arc::new(script([names[1..].iter().fold(expectation, |expectation, each| expectation.then(name(each)))]));
    let calls: Vec<_> = iter::repeat_with(|| {
        let client = client(Arc::clone(&script));
        tokio::spawn(async move { client.datasets().list().send().await.unwrap().remove(0).to_string() })
    })
    .take(50)
    .collect();
    let mut listed = Vec::new();
    for call in calls {
        listed.push(call.await.unwrap());
    }
    listed.sort();
    let mut names = names;
    names.sort();
    assert_eq!(listed, names);
    script.verify().unwrap();
}
