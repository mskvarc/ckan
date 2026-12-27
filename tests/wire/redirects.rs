use crate::portal::{TOKEN, answering, client, status};
use ckan::{
    client::{Client, ClientError, ReqwestTransport},
    http::ResponseError,
};
use http::HeaderName;
use reqwest::redirect::Policy;
use wiremock::{
    Mock,
    MockServer,
    ResponseTemplate,
    matchers::{method, path},
};

/// The path that every call in these tests goes to first.
const ACTION: &str = "/api/3/action/status_show";

/// A server that redirects every call to `location`.
async fn redirecting(status: u16, location: &str) -> MockServer {
    answering(ResponseTemplate::new(status).insert_header("location", location)).await
}

/// A client that sends the token in the header `name`.
fn with_token_in(name: &'static str, address: &str) -> Client<ReqwestTransport> {
    Client::builder()
        .base_url(address.parse().unwrap())
        .token(TOKEN.parse().unwrap())
        .token_header(HeaderName::from_static(name))
        .transport(ReqwestTransport::try_default().unwrap())
        .build()
        .unwrap()
}

#[tokio::test]
async fn a_call_is_not_sent_to_another_origin_whatever_header_has_the_token() {
    for name in ["authorization", "x-ckan-api-key"] {
        for redirect in [301, 302, 303, 307, 308] {
            let elsewhere = answering(status()).await;
            let portal = redirecting(redirect, &format!("{}{ACTION}", elsewhere.uri())).await;
            let error = with_token_in(name, &portal.uri()).site().status_show().send().await.unwrap_err();

            let first = &portal.received_requests().await.unwrap()[0];
            assert_eq!(first.headers[name], TOKEN, "the token went to the site itself");
            assert_eq!(elsewhere.received_requests().await.unwrap().len(), 0, "{name} after {redirect}");
            let ClientError::Response(ResponseError::Redirect { location, .. }) = &error else {
                panic!("{error:?}");
            };
            assert_eq!(location.as_ref().unwrap().as_str(), format!("{}{ACTION}", elsewhere.uri()));
            assert!(!format!("{error:?}").contains(TOKEN));
        }
    }
}

#[tokio::test]
async fn a_call_is_repeated_whole_where_its_own_site_sends_it() {
    let portal = MockServer::start().await;
    Mock::given(path(ACTION))
        .respond_with(ResponseTemplate::new(302).insert_header("location", "/portal/api/3/action/status_show"))
        .mount(&portal)
        .await;
    Mock::given(method("POST"))
        .and(path("/portal/api/3/action/status_show"))
        .respond_with(status())
        .mount(&portal)
        .await;
    client(&portal.uri()).site().status_show().send().await.unwrap();

    let requests = portal.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].headers["authorization"], TOKEN);
    assert_eq!(requests[1].body, b"{}");
}

#[tokio::test]
async fn a_site_that_redirects_without_an_end_is_given_up() {
    let portal = redirecting(307, ACTION).await;
    let error = client(&portal.uri()).site().status_show().send().await.unwrap_err();
    assert!(matches!(error, ClientError::Response(ResponseError::Redirect { .. })));
    assert_eq!(portal.received_requests().await.unwrap().len(), 11);
}

#[tokio::test]
async fn a_policy_of_the_caller_does_not_make_the_transport_follow() {
    let elsewhere = answering(status()).await;
    let portal = redirecting(307, &format!("{}{ACTION}", elsewhere.uri())).await;
    let transport = ReqwestTransport::try_new(reqwest::Client::builder().redirect(Policy::limited(5))).unwrap();
    let client = Client::builder()
        .base_url(portal.uri().parse().unwrap())
        .token(TOKEN.parse().unwrap())
        .transport(transport)
        .build()
        .unwrap();
    assert!(client.site().status_show().send().await.is_err());
    assert_eq!(elsewhere.received_requests().await.unwrap().len(), 0);
}
