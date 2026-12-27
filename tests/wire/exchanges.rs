use crate::portal::{TOKEN, answering, client, status};
use ckan::{
    client::ClientError,
    http::{ActionErrorKind, BodyError, ResponseError, SiteProfile, Unsupported, operation::PackageUpdate},
    model::{CkanVersion, DatasetDraft, Resources},
};
use http::{HeaderValue, header::USER_AGENT};
use serde_json::json;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use wiremock::ResponseTemplate;

#[tokio::test]
async fn a_call_reaches_the_site_as_a_post_of_json() {
    let portal = answering(status()).await;
    let status = client(&format!("{}/portal", portal.uri())).site().status_show().send().await.unwrap();
    assert_eq!(status.site_title, "Open data");

    let requests = portal.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        (requests[0].method.as_str(), requests[0].url.path()),
        ("POST", "/portal/api/3/action/status_show")
    );
    assert_eq!(requests[0].headers["content-type"], "application/json");
    assert_eq!(requests[0].headers["accept"], "application/json");
    assert_eq!(requests[0].headers["authorization"], TOKEN);
    let name = concat!("ckan-rs/", env!("CARGO_PKG_VERSION"), " (https://crates.io/crates/ckan)");
    assert_eq!(requests[0].headers["user-agent"], name);
    assert_eq!(requests[0].body, b"{}");
}

#[tokio::test]
async fn a_client_made_from_another_sends_what_it_was_made_with() {
    let portal = answering(status()).await;
    let client = client(&portal.uri());
    client.without_token().site().status_show().send().await.unwrap();
    client.with_token("another".parse().unwrap()).site().status_show().send().await.unwrap();
    let named = client.with_header(USER_AGENT, HeaderValue::from_static("sync/1.0")).unwrap();
    named.by_ref().site().status_show().send().await.unwrap();

    let requests = portal.received_requests().await.unwrap();
    let sent = |index: usize, name: &str| requests[index].headers.get(name).map(|value| value.to_str().unwrap());
    assert_eq!(sent(0, "authorization"), None);
    assert_eq!(sent(1, "authorization"), Some("another"));
    assert_eq!((sent(2, "authorization"), sent(2, "user-agent")), (Some(TOKEN), Some("sync/1.0")));
}

#[tokio::test]
async fn a_client_with_heads_returns_what_came_with_the_result() {
    let portal = answering(status().insert_header("server", "nginx")).await;
    let answered = client(&portal.uri()).with_heads().site().status_show().send().await.unwrap();
    assert_eq!(answered.result.site_title, "Open data");
    assert_eq!(answered.help.unwrap().path(), "/api/3/action/help_show");
    assert_eq!(answered.changed_entities, None);
    assert_eq!(
        (answered.head.status.as_u16(), &answered.head.headers["server"]),
        (200, &HeaderValue::from_static("nginx"))
    );
}

#[tokio::test]
async fn a_call_the_site_would_misread_is_not_sent() {
    let portal = answering(ResponseTemplate::new(200).set_body_json(json!({ "success": true, "result": {} }))).await;
    let client = client(&portal.uri());
    let running = |minor| SiteProfile::builder().version(CkanVersion::new(2, minor, 0)).build();
    // Before CKAN 2.12, a site would remove the resources.
    let draft = DatasetDraft::builder().name("air-quality-2025").build().unwrap();
    let keeping = PackageUpdate::builder("air-quality-2025", &draft).resources(Resources::Keep).build();

    let unknown = client.send(&keeping).await;
    assert!(matches!(unknown, Err(ClientError::Unsupported(Unsupported::UnknownRelease { .. }))));
    let older = client.with_profile(running(11)).send(&keeping).await;
    assert!(matches!(older, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
    assert_eq!(portal.received_requests().await.unwrap().len(), 0);

    // This server doesn't answer with a dataset, but it does answer.
    let answered = client.with_profile(running(12)).send(&keeping).await;
    assert!(matches!(answered, Err(ClientError::Response(ResponseError::Result { .. }))));
    assert_eq!(portal.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn an_error_of_the_action_is_read_from_the_wire() {
    let body = json!({ "success": false, "error": { "__type": "Authorization Error", "message": "Access denied" } });
    let portal = answering(ResponseTemplate::new(403).set_body_json(body)).await;
    let error = client(&portal.uri()).site().status_show().send().await.unwrap_err();
    assert_eq!(error.kind(), Some(&ActionErrorKind::Authorization));
    assert_eq!(error.action_error().unwrap().to_string(), "not authorized: Access denied");
}

#[tokio::test]
async fn the_page_of_a_firewall_is_no_error_of_the_action() {
    let page = ResponseTemplate::new(403).set_body_raw("<html>Request blocked</html>", "text/html; charset=utf-8");
    let portal = answering(page).await;
    let error = client(&portal.uri()).site().status_show().send().await.unwrap_err();
    assert_eq!(error.kind(), None);
    let ClientError::Response(ResponseError::NotCkan { media_type, response, .. }) = error else {
        panic!("{error:?}");
    };
    assert_eq!(media_type.unwrap().to_string(), "text/html; charset=utf-8");
    assert_eq!(response.body(), "<html>Request blocked</html>");
}

#[tokio::test]
async fn a_site_that_refuses_to_tell_its_status_leaves_the_profile_as_it_was() {
    let refusal = json!({ "success": false, "error": { "__type": "Authorization Error", "message": "Authentication required" } });
    let known = SiteProfile::builder().version(CkanVersion::new(2, 11, 3)).build();
    for refused in [
        ResponseTemplate::new(401).set_body_json(&refusal),
        ResponseTemplate::new(403).set_body_json(&refusal),
        ResponseTemplate::new(401),
        ResponseTemplate::new(403).set_body_raw("<html>Request blocked</html>", "text/html; charset=utf-8"),
    ] {
        let portal = answering(refused).await;
        let client = client(&portal.uri());
        assert_eq!(*client.detect().await.unwrap().endpoint().profile(), SiteProfile::unknown());
        let detected = client.with_profile(known.clone()).detect().await.unwrap();
        assert_eq!(*detected.endpoint().profile(), known);
    }
}

#[tokio::test]
async fn a_site_that_fails_or_is_no_ckan_is_not_detected() {
    let missing = json!({ "success": false, "error": { "__type": "Not Found Error", "message": "Not found" } });
    for failed in [
        ResponseTemplate::new(404).set_body_raw("<html>Not found</html>", "text/html; charset=utf-8"),
        ResponseTemplate::new(404).set_body_json(missing),
        ResponseTemplate::new(429),
        ResponseTemplate::new(503),
        ResponseTemplate::new(200).set_body_raw("<html>Welcome</html>", "text/html; charset=utf-8"),
    ] {
        let portal = answering(failed).await;
        assert!(matches!(client(&portal.uri()).detect().await, Err(ClientError::Response(_))));
    }
}

#[tokio::test]
async fn an_empty_answer_is_no_answer_of_ckan() {
    let portal = answering(ResponseTemplate::new(502)).await;
    let error = client(&portal.uri()).site().status_show().send().await.unwrap_err();
    assert!(matches!(error, ClientError::Response(ResponseError::NotCkan { source: BodyError::Empty, .. })));
}

#[tokio::test]
async fn a_connection_that_ends_in_the_middle_of_the_answer_is_an_error_of_the_transport() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let site = tokio::spawn(async move {
        let (mut connection, _) = listener.accept().await.unwrap();
        let read = connection.read(&mut [0; 4096]).await.unwrap();
        assert_ne!(read, 0);
        let answer = b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 500\r\n\r\n{\"help\": ";
        connection.write_all(answer).await.unwrap();
    });
    let error = client(&address).site().status_show().send().await.unwrap_err();
    assert!(
        matches!(&error, ClientError::Transport(error) if !error.is_connect() && !error.is_timeout()),
        "{error:?}"
    );
    site.await.unwrap();
}

#[tokio::test]
async fn a_site_that_cannot_be_reached_is_an_error_of_the_transport_that_does_not_show_the_token() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let error = client(&address).site().status_show().send().await.unwrap_err();
    assert!(matches!(&error, ClientError::Transport(error) if error.is_connect() && !error.is_timeout()));
    assert!(!format!("{error:?}").contains(TOKEN));
}
