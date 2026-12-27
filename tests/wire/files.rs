use crate::{
    form::{self, File},
    portal::{TOKEN, answering, client},
};
use bytes::Bytes;
use ckan::{
    client::{Client, ClientError, ReqwestTransport},
    http::{
        FileStream,
        RequestError,
        ResponseError,
        SiteProfile,
        Unsupported,
        Upload,
        download::ResourceDownload,
        operation::{ArgumentsError, PackageRevise, ResourceCreate},
    },
    model::{CkanVersion, FieldPath, FieldsError, OtherFields, ResourceDraft},
};
use futures_util::{StreamExt, TryStreamExt};
use http::{HeaderName, HeaderValue, Request, header::USER_AGENT};
use serde_json::json;
use std::{
    io,
    pin::Pin,
    task::{Context, Poll},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt, ReadBuf, copy},
    net::TcpListener,
};
use tokio_util::io::{ReaderStream, StreamReader};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

/// Where a client downloads the resource `a1b2` of the dataset `air` from.
const FILE: &str = "/dataset/air/resource/a1b2/download";

/// A resource as a site returns it.
fn resource() -> serde_json::Value {
    json!({
        "id": "a1b2", "package_id": "air", "position": 0, "url": "a.csv", "name": "a", "description": null, "format": "CSV",
        "hash": "", "size": 4, "mimetype": null, "mimetype_inner": null, "resource_type": null, "url_type": "upload",
        "cache_url": null, "cache_last_updated": null, "created": "2025-01-01T00:00:00", "last_modified": null,
        "metadata_modified": "2025-01-01T00:00:00", "state": "active",
    })
}

/// A file with these bytes that claims to have `size` of them.
fn file(content: &'static [u8], size: u64) -> FileStream {
    FileStream::new("a \"b\".csv", size, ReaderStream::with_capacity(content, 3))
}

/// A site where the resource is a link to `location`.
async fn linking(location: &str) -> MockServer {
    let site = MockServer::start().await;
    let redirect = ResponseTemplate::new(302).insert_header("location", location);
    Mock::given(path(FILE)).respond_with(redirect).mount(&site).await;
    site
}

#[tokio::test]
async fn a_download_goes_to_another_origin_without_the_token_and_without_any_header_of_the_site() {
    let elsewhere = answering(ResponseTemplate::new(200).set_body_raw("a,b\n", "text/csv")).await;
    let site = linking(&format!("{}/data.csv", elsewhere.uri())).await;
    for token_header in ["authorization", "x-ckan-api-key"] {
        let client = Client::builder()
            .base_url(site.uri().parse().unwrap())
            .token(TOKEN.parse().unwrap())
            .token_header(HeaderName::from_static(token_header))
            .transport(ReqwestTransport::try_default().unwrap())
            .build()
            .unwrap()
            .with_header(USER_AGENT, HeaderValue::from_static("sync/1.0"))
            .unwrap();
        let download = client.resources().download("air", "a1b2");
        let whole = download.clone().send().await.unwrap();
        assert_eq!(
            (&*whole.content, whole.media_type().unwrap().to_string()),
            (&b"a,b\n"[..], "text/csv".to_owned())
        );
        let mut pieces = download.stream().await.unwrap();
        assert_eq!((pieces.remaining(), pieces.media_type().unwrap().to_string()), (Some(4), "text/csv".to_owned()));
        assert_eq!(pieces.next().await.unwrap().unwrap(), "a,b\n");
        assert!(pieces.next().await.is_none());
    }
    for request in site.received_requests().await.unwrap() {
        assert_eq!(request.method.as_str(), "GET");
        assert!(request.headers.values().any(|value| value == TOKEN));
    }
    let requests = elsewhere.received_requests().await.unwrap();
    assert_eq!(requests.len(), 4);
    for request in requests {
        assert_eq!(request.url.path(), "/data.csv");
        assert!(
            !request.headers.values().any(|value| value == TOKEN || value == "sync/1.0"),
            "{:?}",
            request.headers
        );
        assert_eq!(request.body, b"");
    }
}

#[tokio::test]
async fn a_download_stays_with_the_token_on_the_site() {
    let site = linking("/storage/a.csv").await;
    let file = ResponseTemplate::new(200).set_body_string("a,b\n");
    Mock::given(path("/storage/a.csv")).respond_with(file).mount(&site).await;
    let client = client(&site.uri());
    client.resources().download("air", "a1b2").send().await.unwrap();
    client.resources().download("air", "a1b2").stream().await.unwrap();
    for request in site.received_requests().await.unwrap() {
        assert_eq!(request.headers["authorization"], TOKEN);
        assert_eq!(request.headers["accept"], "*/*");
    }
}

#[tokio::test]
async fn an_answer_that_is_not_the_file_is_an_error_with_the_start_of_its_page() {
    let page = "x".repeat(100_000);
    let site = answering(ResponseTemplate::new(403).set_body_string(&*page)).await;
    let client = client(&site.uri());
    let whole = client.resources().download("air", "a1b2").send().await.unwrap_err();
    let ClientError::Response(ResponseError::NoFile { response }) = whole else {
        panic!("{whole:?}");
    };
    assert_eq!((response.status().as_u16(), response.body().len()), (403, 100_000));
    let cut_off = client.resources().download("air", "a1b2").stream().await.unwrap_err();
    let ClientError::Response(ResponseError::NoFile { response }) = cut_off else {
        panic!("{cut_off:?}");
    };
    assert_eq!((response.status().as_u16(), response.body().len()), (403, 65_536));
}

#[tokio::test]
async fn a_site_that_redirects_without_an_end_does_not_send_the_file() {
    let site = linking(FILE).await;
    let error = client(&site.uri()).resources().download("air", "a1b2").stream().await.unwrap_err();
    assert!(matches!(error, ClientError::Response(ResponseError::Redirect { .. })));
    assert_eq!(site.received_requests().await.unwrap().len(), 11);
}

#[tokio::test]
async fn a_file_that_ends_too_early_is_an_error_after_what_was_received() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let site = tokio::spawn(async move {
        let (mut connection, _) = listener.accept().await.unwrap();
        assert_ne!(connection.read(&mut [0; 4096]).await.unwrap(), 0);
        connection.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 500\r\n\r\na,b\n").await.unwrap();
    });
    let mut pieces = client(&address).resources().download("air", "a1b2").stream().await.unwrap();
    assert_eq!(pieces.next().await.unwrap().unwrap(), "a,b\n");
    assert!(pieces.next().await.unwrap().is_err());
    site.await.unwrap();
}

#[tokio::test]
async fn a_download_is_a_stream_of_its_pieces() {
    let site = answering(ResponseTemplate::new(200).set_body_raw("a,b\n1,2\n", "text/csv")).await;
    let pieces = client(&site.uri()).resources().download("air", "a1b2").stream().await.unwrap();
    let mut file = Vec::new();
    let mut reader = StreamReader::new(pieces.map_err(io::Error::other));
    assert_eq!(copy(&mut reader, &mut file).await.unwrap(), 8);
    assert_eq!(file, b"a,b\n1,2\n");
}

#[tokio::test]
async fn the_stream_of_a_file_that_ends_too_early_ends_with_an_error() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let site = tokio::spawn(async move {
        let (mut connection, _) = listener.accept().await.unwrap();
        assert_ne!(connection.read(&mut [0; 4096]).await.unwrap(), 0);
        connection.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 500\r\n\r\na,b\n").await.unwrap();
    });
    let pieces = client(&address).resources().download("air", "a1b2").stream().await.unwrap();
    let pieces: Vec<_> = pieces.collect().await;
    assert_eq!(pieces.len(), 2);
    assert_eq!(pieces[0].as_ref().unwrap(), "a,b\n");
    assert!(pieces[1].is_err());
    site.await.unwrap();
}

#[tokio::test]
async fn a_file_is_uploaded_piece_by_piece_with_the_size_of_the_whole() {
    let site = answering(ResponseTemplate::new(200).set_body_json(json!({ "success": true, "result": resource() }))).await;
    let client = client(&site.uri());
    let draft = ResourceDraft::builder().name("a").size(4).build();
    let created = client
        .with_heads()
        .resources()
        .create("air", &draft)
        .send_streaming(file(b"a,b\n", 4))
        .await
        .unwrap();
    assert_eq!((created.result.id.as_str(), created.head.status.as_u16()), ("a1b2", 200));

    let received = site.received_requests().await.unwrap().remove(0);
    assert_eq!((received.method.as_str(), received.url.path()), ("POST", "/api/3/action/resource_create"));
    assert_eq!(received.headers["authorization"], TOKEN);
    assert_eq!(received.headers["accept"], "application/json");
    assert_eq!(received.headers["content-length"], received.body.len().to_string());
    assert!(!received.headers.contains_key("transfer-encoding"));
    let mut request = Request::new(Bytes::from(received.body));
    *request.headers_mut() = received.headers;
    let (arguments, files) = form::sent(&request);
    assert_eq!(arguments, json!({ "package_id": "air", "name": "a", "size": 4 }));
    let expected = File {
        argument: "upload".to_owned(),
        name: "a \"b\".csv".to_owned(),
        media_type: "application/octet-stream".to_owned(),
        content: b"a,b\n".to_vec(),
    };
    assert_eq!(files, [expected]);
}

#[tokio::test]
async fn a_file_of_another_size_than_was_given_is_an_error_of_the_transport() {
    let site = answering(ResponseTemplate::new(200).set_body_json(json!({ "success": true, "result": resource() }))).await;
    let client = client(&site.uri());
    let draft = ResourceDraft::builder().build();
    for size in [3, 5] {
        let failed = client.resources().create("air", &draft).send_streaming(file(b"a,b\n", size)).await;
        assert!(matches!(failed, Err(ClientError::Transport(_))), "{failed:?}");
    }
    let broken = ReaderStream::new(Broken);
    let failed = client.resources().create("air", &draft).send_streaming(FileStream::new("a", 4, broken)).await;
    assert!(matches!(failed, Err(ClientError::Transport(_))), "{failed:?}");
}

/// A file that can't be read.
struct Broken;

impl AsyncRead for Broken {
    fn poll_read(self: Pin<&mut Self>, _: &mut Context<'_>, _: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Err(io::Error::other("the disk is gone")))
    }
}

#[tokio::test]
async fn an_upload_that_is_redirected_is_an_error_even_on_the_same_site() {
    let site = answering(ResponseTemplate::new(308).insert_header("location", "/elsewhere")).await;
    let draft = ResourceDraft::builder().build();
    let failed = client(&site.uri()).resources().create("air", &draft).send_streaming(file(b"a,b\n", 4)).await;
    assert!(matches!(failed, Err(ClientError::Response(ResponseError::Redirect { .. }))), "{failed:?}");
    assert_eq!(site.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn a_file_that_goes_piece_by_piece_needs_the_release_that_takes_it() {
    let site = answering(ResponseTemplate::new(200).set_body_json(json!({ "success": true, "result": {} }))).await;
    let running = |minor| {
        let profile = SiteProfile::builder().version(CkanVersion::new(2, minor, 0)).build();
        client(&site.uri()).with_profile(profile)
    };
    let older = running(11);
    let logo = older.site().config_option_update().send_streaming(file(b"a,b\n", 4)).await;
    assert!(matches!(logo, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
    // Without the logo, an older site takes the same call.
    let title = older.site().config_option_update().options([("ckan.site_title", "Open data")]);
    title.send().await.unwrap();
    assert_eq!(site.received_requests().await.unwrap().len(), 1);

    for client in [client(&site.uri()), running(12)] {
        let update = client.site().config_option_update().options([("ckan.site_title", "Open data")]);
        update.send_streaming(file(b"a,b\n", 4)).await.unwrap();
    }
    let received = site.received_requests().await.unwrap().remove(2);
    let mut request = Request::new(Bytes::from(received.body));
    *request.headers_mut() = received.headers;
    let (arguments, files) = form::sent(&request);
    assert_eq!(arguments, json!({ "ckan.site_title": "Open data" }));
    assert_eq!((files.len(), &*files[0].argument), (1, "logo_upload"));
}

/// The argument that has two values, if that's why nothing was sent.
fn repeated<T, E>(sent: Result<T, ClientError<E>>) -> Option<String> {
    match sent {
        Err(ClientError::Request(RequestError::Arguments(ArgumentsError::Members(FieldsError::Repeated { name })))) => Some(name),
        Ok(_) | Err(_) => None,
    }
}

#[tokio::test]
async fn a_call_with_two_files_for_one_argument_is_not_sent() {
    let site = answering(ResponseTemplate::new(200)).await;
    let client = client(&site.uri());
    let upload = || Upload::new("a.csv", "a");
    let draft = ResourceDraft::builder().name("a").build();

    let whole = ResourceCreate::builder("air", &draft).upload(upload()).build();
    assert_eq!(
        repeated(client.send_streaming(&whole, "upload", file(b"b", 1)).await).as_deref(),
        Some("upload")
    );

    let named = ResourceDraft::builder().other(OtherFields::default().with("upload", "a.csv")).build();
    assert_eq!(
        repeated(client.resources().create("air", &named).upload(upload()).send().await).as_deref(),
        Some("upload")
    );

    let first = FieldPath::from("resources").nth(0);
    let revise = PackageRevise::builder("air").upload(first.clone(), upload()).upload(first, upload()).build();
    assert_eq!(repeated(client.send(&revise).await).as_deref(), Some("update__resources__0__upload"));
    assert_eq!(site.received_requests().await.unwrap().len(), 0);
}

#[tokio::test]
async fn a_download_that_leaves_the_web_is_an_error_with_the_address() {
    for location in ["ftp://files.example.org/a.csv", "file:///a.csv"] {
        let site = linking(location).await;
        let client = client(&site.uri());
        let whole = client.resources().download("air", "a1b2").send().await.unwrap_err();
        let pieces = client.resources().download("air", "a1b2").stream().await.unwrap_err();
        for error in [whole, pieces] {
            let ClientError::Response(ResponseError::Redirect { location: Some(address), .. }) = error else {
                panic!("{error:?}");
            };
            assert_eq!(address.as_str(), location);
        }
    }
}

#[tokio::test]
async fn a_download_whose_path_would_lead_elsewhere_is_not_sent() {
    let site = answering(ResponseTemplate::new(200)).await;
    let client = client(&site.uri());
    for (dataset, resource) in [("..", "a1b2"), ("air", ".")] {
        let refused = client.download(ResourceDownload::new(dataset, resource)).send().await;
        assert!(
            matches!(refused, Err(ClientError::Request(RequestError::PathPart { .. }))),
            "{dataset} {resource}"
        );
    }
    assert_eq!(site.received_requests().await.unwrap().len(), 0);
    client.resources().download("a..b", "...").send().await.unwrap();
    assert_eq!(site.received_requests().await.unwrap()[0].url.path(), "/dataset/a..b/resource/.../download");
}
