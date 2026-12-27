use crate::portal::{answering, client};
use bytes::Bytes;
use ckan::{
    client::{Client, ClientError, Transport},
    http::ActionErrorKind,
    query::solr::Order,
};
use futures_util::{StreamExt, TryStreamExt};
use http::{Request as HttpRequest, Response};
use serde_json::{Value, json};
use std::{
    convert::Infallible,
    future::{pending, poll_fn},
    pin::pin,
    sync::atomic::{AtomicUsize, Ordering},
    task::Poll,
};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate, matchers::any};

/// The most datasets the site returns, whatever a call asks for.
const LIMIT: usize = 3;

/// A site where this many datasets match, and which returns at most [`LIMIT`] of them.
struct Lowering {
    datasets: usize,
}

impl Respond for Lowering {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let arguments: Value = request.body_json().unwrap();
        let start = usize::try_from(arguments["start"].as_u64().unwrap_or(0)).unwrap();
        let end = self.datasets.min(start + LIMIT);
        let results: Vec<Value> = (start.min(end)..end).map(dataset).collect();
        ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "result": { "count": self.datasets, "results": results, "sort": arguments["sort"], "facets": {}, "search_facets": {} },
        }))
    }
}

/// The dataset at this place in the list.
fn dataset(place: usize) -> Value {
    json!({
        "id": place.to_string(), "name": format!("dataset-{place}"), "title": null, "notes": null, "url": null, "version": null,
        "author": null, "author_email": null, "maintainer": null, "maintainer_email": null, "license_id": null,
        "license_title": null, "isopen": false, "private": false, "state": "active", "type": "dataset", "owner_org": null,
        "organization": null, "creator_user_id": null, "metadata_created": "2025-01-01T00:00:00",
        "metadata_modified": "2025-01-01T00:00:00", "num_resources": 0, "num_tags": 0, "resources": [], "tags": [],
        "groups": [], "relationships_as_subject": [], "relationships_as_object": [],
    })
}

/// The site, and what it has been asked for so far.
async fn site(datasets: usize) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(any()).respond_with(Lowering { datasets }).mount(&server).await;
    server
}

/// The arguments of each call the site received.
async fn received(site: &MockServer) -> Vec<Value> {
    let requests = site.received_requests().await.unwrap();
    requests.iter().map(|request| request.body_json().unwrap()).collect()
}

#[tokio::test]
async fn the_next_page_starts_after_what_was_returned_and_not_after_what_was_asked_for() {
    let site = site(7).await;
    let client = client(&site.uri());
    let datasets = client.datasets().search().rows(100).pages().try_collect().await.unwrap();
    let ids: Vec<&str> = datasets.iter().map(|dataset| dataset.id.as_str()).collect();
    assert_eq!(ids, ["0", "1", "2", "3", "4", "5", "6"]);
    let sort = "score desc, id asc";
    assert_eq!(
        received(&site).await,
        [
            json!({ "rows": 100, "sort": sort }),
            json!({ "rows": 100, "sort": sort, "start": 3 }),
            json!({ "rows": 100, "sort": sort, "start": 6 }),
        ]
    );
}

#[tokio::test]
async fn a_walk_ends_with_the_last_dataset_and_not_with_an_empty_page() {
    for (datasets, calls) in [(0, 1), (3, 1), (4, 2), (6, 2)] {
        let site = site(datasets).await;
        let client = client(&site.uri());
        assert_eq!(client.datasets().search().pages().try_collect().await.unwrap().len(), datasets);
        assert_eq!(received(&site).await.len(), calls, "{datasets}");
    }
}

#[tokio::test]
async fn a_walk_starts_where_the_caller_says_and_keeps_the_order_of_the_caller() {
    let site = site(7).await;
    let client = client(&site.uri());
    let search = client.datasets().search().start(5).sort([Order::descending("metadata_created")]);
    let mut pages = search.pages();
    let page = pages.next().await.unwrap().unwrap();
    assert_eq!((page.count, page.results.len()), (7, 2));
    assert!(pages.next().await.is_none());
    assert_eq!(received(&site).await, [json!({ "sort": "metadata_created desc, id asc", "start": 5 })]);
}

#[tokio::test]
async fn the_pages_of_a_client_with_heads_come_with_them() {
    let site = site(4).await;
    let client = client(&site.uri()).with_heads();
    let mut pages = client.datasets().search().pages();
    while let Some(page) = pages.next().await {
        assert_eq!(page.unwrap().head.status, 200);
    }
    assert_eq!(received(&site).await.len(), 2);
}

#[tokio::test]
async fn an_error_ends_the_walk() {
    let body = json!({ "success": false, "error": { "__type": "Search Error", "message": "it broke" } });
    let site = answering(ResponseTemplate::new(409).set_body_json(body)).await;
    let client = client(&site.uri());
    let mut pages = client.datasets().search().pages();
    let error: ClientError<_> = pages.next().await.unwrap().unwrap_err();
    assert_eq!(error.kind(), Some(&ActionErrorKind::Search));
    assert!(pages.next().await.is_none());
}

#[tokio::test]
async fn a_walk_as_a_stream_has_the_same_pages_and_sends_a_call_only_when_it_is_asked_for_one() {
    let site = site(7).await;
    let client = client(&site.uri());
    let mut pages = client.datasets().search().rows(100).pages().into_stream();
    assert_eq!(received(&site).await.len(), 0);
    assert_eq!(pages.next().await.unwrap().unwrap().results.len(), 3);
    assert_eq!(received(&site).await.len(), 1);
    let rest: Vec<_> = pages.try_collect().await.unwrap();
    assert_eq!(rest.iter().map(|page| page.results.len()).collect::<Vec<_>>(), [3, 1]);
    assert_eq!(received(&site).await.len(), 3);
}

#[tokio::test]
async fn the_stream_of_a_client_with_heads_has_them() {
    let site = site(4).await;
    let client = client(&site.uri()).with_heads();
    let pages: Vec<_> = client.datasets().search().pages().into_stream().try_collect().await.unwrap();
    assert_eq!(pages.iter().map(|page| page.head.status.as_u16()).collect::<Vec<_>>(), [200, 200]);
}

#[tokio::test]
async fn an_error_ends_the_stream_of_a_walk() {
    let body = json!({ "success": false, "error": { "__type": "Search Error", "message": "it broke" } });
    let site = answering(ResponseTemplate::new(409).set_body_json(body)).await;
    let client = client(&site.uri());
    let mut pages = client.datasets().search().pages().into_stream();
    let error: ClientError<_> = pages.next().await.unwrap().unwrap_err();
    assert_eq!(error.kind(), Some(&ActionErrorKind::Search));
    assert!(pages.next().await.is_none());
    assert!(pages.next().await.is_none());
    assert_eq!(site.received_requests().await.unwrap().len(), 1);
}

/// A site with this many groups, which returns at most [`LIMIT`] of their names and doesn't say how many there are.
struct Groups(usize);

impl Respond for Groups {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let arguments: Value = request.body_json().unwrap();
        let start = usize::try_from(arguments["offset"].as_u64().unwrap_or(0)).unwrap();
        let end = self.0.min(start + LIMIT);
        let names: Vec<String> = (start.min(end)..end).map(|place| format!("group-{place}")).collect();
        ResponseTemplate::new(200).set_body_json(json!({ "success": true, "result": names }))
    }
}

#[tokio::test]
async fn a_list_without_a_count_is_walked_by_name_until_a_page_is_empty() {
    for (groups, offsets) in [(0, vec![0]), (3, vec![0, 3]), (7, vec![0, 3, 6, 7])] {
        let site = MockServer::start().await;
        Mock::given(any()).respond_with(Groups(groups)).mount(&site).await;
        let client = client(&site.uri());
        let names = client.groups().list().limit(100).q("water").pages().try_collect().await.unwrap();
        assert_eq!(
            names.iter().map(ToString::to_string).collect::<Vec<_>>(),
            (0..groups).map(|place| format!("group-{place}")).collect::<Vec<_>>()
        );
        let expected = offsets.iter().map(|offset| match offset {
            0 => json!({ "q": "water", "sort": "name asc", "limit": 100 }),
            offset => json!({ "q": "water", "sort": "name asc", "limit": 100, "offset": offset }),
        });
        assert_eq!(received(&site).await, expected.collect::<Vec<_>>());
    }
}

#[tokio::test]
async fn a_walk_through_the_organizations_starts_where_the_caller_says() {
    let site = MockServer::start().await;
    Mock::given(any()).respond_with(Groups(5)).mount(&site).await;
    let names = client(&site.uri())
        .organizations()
        .list()
        .offset(1)
        .limit(100)
        .pages()
        .try_collect()
        .await
        .unwrap();
    assert_eq!(
        names.iter().map(ToString::to_string).collect::<Vec<_>>(),
        ["group-1", "group-2", "group-3", "group-4"]
    );
}

/// A site that puts a new item at the front of its list after each of the first two calls, and returns two items at a
/// time. It doesn't answer the call with the number `silent`.
struct Growing {
    calls: AtomicUsize,
    silent: Option<usize>,
    item: fn(usize) -> Value,
}

impl Growing {
    /// A client for the site, whose list starts out with items 4 to 0.
    fn client(item: fn(usize) -> Value) -> Client<Growing> {
        Growing::silent_at(None, item)
    }

    /// The same, for a site that doesn't answer one of the calls.
    fn silent_at(silent: Option<usize>, item: fn(usize) -> Value) -> Client<Growing> {
        let calls = AtomicUsize::new(0);
        Client::builder()
            .base_url("https://data.example.org".parse().unwrap())
            .transport(Growing { calls, silent, item })
            .build()
            .unwrap()
    }
}

impl Transport for Growing {
    type Error = Infallible;

    async fn send(&self, request: HttpRequest<Bytes>) -> Result<Response<Bytes>, Infallible> {
        let call = self.calls.fetch_add(1, Ordering::Relaxed);
        if self.silent == Some(call) {
            pending::<()>().await;
        }
        let arguments: Value = serde_json::from_slice(request.body()).unwrap();
        let start = arguments["offset"].as_u64().or_else(|| arguments["start"].as_u64()).unwrap_or(0);
        let all: Vec<Value> = (0..5 + call.min(2)).rev().map(self.item).collect();
        let page: Vec<Value> = all.iter().skip(usize::try_from(start).unwrap()).take(2).cloned().collect();
        let result = if request.uri().path().ends_with("package_search") {
            json!({ "count": all.len(), "results": page })
        } else {
            json!(page)
        };
        Ok(Response::new(Bytes::from(json!({ "success": true, "result": result }).to_string())))
    }
}

/// An activity with the number `id`.
fn activity(id: usize) -> Value {
    json!({ "id": id.to_string(), "timestamp": null, "user_id": null, "object_id": null, "activity_type": null, "data": {} })
}

#[tokio::test]
async fn an_item_is_returned_once_when_others_come_before_it_during_the_walk() {
    let expected = ["4", "3", "2", "1", "0"];
    let client = Growing::client(activity);
    let activities = client.activities().package_list("air").pages().try_collect().await.unwrap();
    assert_eq!(activities.iter().map(|activity| activity.id.as_str()).collect::<Vec<_>>(), expected);

    let client = Growing::client(dataset);
    let datasets = client.datasets().search().pages().try_collect().await.unwrap();
    assert_eq!(datasets.iter().map(|dataset| dataset.id.as_str()).collect::<Vec<_>>(), expected);

    let client = Growing::client(|place| json!(format!("group-{place}")));
    let names = client.organizations().list().pages().try_collect().await.unwrap();
    assert_eq!(
        names.iter().map(ToString::to_string).collect::<Vec<_>>(),
        expected.map(|place| format!("group-{place}"))
    );
}

#[tokio::test]
async fn a_page_that_was_not_waited_for_is_asked_for_again() {
    let client = Growing::silent_at(Some(1), activity);
    let mut pages = client.activities().package_list("air").pages();
    let mut ids = Vec::new();
    ids.extend(pages.next().await.unwrap().unwrap());
    {
        let mut second = pin!(pages.next());
        poll_fn(|context| {
            assert!(second.as_mut().poll(context).is_pending());
            Poll::Ready(())
        })
        .await;
    }
    while let Some(page) = pages.next().await {
        ids.extend(page.unwrap());
    }
    assert_eq!(ids.iter().map(|activity| activity.id.as_str()).collect::<Vec<_>>(), ["4", "3", "2", "1", "0"]);
}
