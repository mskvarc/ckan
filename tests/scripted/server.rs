use crate::site::json;
use ckan::{
    client::{Client, ReqwestTransport},
    http::{
        ApiEndpoint,
        FileStream,
        operation::{PackageList, ResourceCreate},
    },
    model::ResourceDraft,
    scripted::{Answer, Calls, Expectation, Script, Server, ServerError, builders::ScriptBuilder},
};
use serde_json::json;
use std::{io::Cursor, net::Ipv4Addr, sync::Arc};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    task::JoinHandle,
};
use tokio_util::io::ReaderStream;

/// A server for a script with these expectations.
fn serving<'o>(expectations: impl IntoIterator<Item = Expectation<'o>>) -> (Arc<Script>, JoinHandle<Result<(), ServerError>>) {
    let server = Server::bind((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
    let script = Script::builder().endpoint(server.endpoint().unwrap());
    let script = expectations.into_iter().fold(script, ScriptBuilder::expectation);
    let script = Arc::new(script.build().unwrap());
    let task = tokio::spawn(server.serve(Arc::clone(&script)));
    (script, task)
}

/// A client for the site.
fn client(site: &ApiEndpoint) -> Client<ReqwestTransport> {
    Client::builder()
        .base_url(site.base_url().clone())
        .transport(ReqwestTransport::try_default().unwrap())
        .build()
        .unwrap()
}

/// An answer to `package_list` with one name.
fn name(name: &str) -> Answer {
    Answer::result(json(&json!([name])))
}

#[tokio::test(flavor = "multi_thread")]
async fn several_servers_answer_several_clients_at_the_same_time() {
    let list = PackageList::builder().build();
    let sites: Vec<_> = ["a", "b", "c"]
        .map(|site| (site, serving([Expectation::of(&list).answer(name(site)).calls(Calls::Exactly(20))])))
        .into();
    let mut calls = Vec::new();
    for (expected, (script, _)) in &sites {
        for _ in 0..20 {
            let client = client(script.endpoint());
            let expected = expected.to_owned();
            calls.push(tokio::spawn(async move {
                assert_eq!(client.datasets().list().send().await.unwrap()[0].as_str(), expected);
            }));
        }
    }
    for call in calls {
        call.await.unwrap();
    }
    for (_, (script, task)) in sites {
        script.verify().unwrap();
        task.abort();
    }
}

#[tokio::test]
async fn a_file_goes_up_piece_by_piece() {
    let draft = ResourceDraft::builder().name("a").build();
    let create = ResourceCreate::builder("air", &draft).build();
    let resource = json!({ "id": "a1b2", "package_id": "air", "url": "a.csv", "state": "active" });
    let (script, task) = serving([Expectation::of(&create).answer(Answer::result(json(&resource)))]);
    let content = "station,reading\n".repeat(20_000);
    let size = content.len().try_into().unwrap();
    let file = FileStream::new("a.csv", size, ReaderStream::new(Cursor::new(content.clone())));
    client(script.endpoint()).resources().create("air", &draft).send_streaming(file).await.unwrap();
    let received = script.received().remove(0);
    assert!(received.body().windows(content.len()).any(|window| window == content.as_bytes()));
    script.verify().unwrap();
    task.abort();
}

#[tokio::test]
async fn a_connection_that_fails_concerns_no_other() {
    let list = PackageList::builder().build();
    let (script, task) = serving([Expectation::of(&list).answer(name("a"))]);
    let address = script.endpoint().base_url().socket_addrs(|| None).unwrap()[0];
    drop(TcpStream::connect(address).await.unwrap());
    let mut nonsense = TcpStream::connect(address).await.unwrap();
    nonsense.write_all(b"this is no HTTP\r\n\r\n").await.unwrap();
    let mut broken_off = TcpStream::connect(address).await.unwrap();
    broken_off
        .write_all(b"POST /api/3/action/package_list HTTP/1.1\r\ncontent-length: 9\r\n\r\n{")
        .await
        .unwrap();
    drop(broken_off);
    let mut answer = Vec::new();
    nonsense.read_to_end(&mut answer).await.unwrap();
    assert!(answer.starts_with(b"HTTP/1.1 400"));
    client(script.endpoint()).datasets().list().send().await.unwrap();
    script.verify().unwrap();
    task.abort();
}

#[tokio::test]
async fn a_server_that_is_dropped_closes_its_connections() {
    let list = PackageList::builder().build();
    let (script, task) = serving([Expectation::of(&list).answer(name("a"))]);
    let client = client(script.endpoint());
    client.datasets().list().send().await.unwrap();
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(client.datasets().list().send().await.is_err());
    assert_eq!(script.received().len(), 1);
}

#[test]
fn an_address_that_is_taken_is_refused() {
    let first = Server::bind((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
    let refused = Server::bind(first.address());
    assert!(matches!(refused, Err(ServerError::Bind { address, .. }) if address == first.address()));
}
