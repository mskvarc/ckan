use crate::site::{client, json, script};
use ckan::{
    client::ClientError,
    http::{
        FileStream,
        Upload,
        download::{DatastoreDump, DumpFormat, ResourceDownload},
        operation::ResourceCreate,
    },
    model::ResourceDraft,
    query::filter::field,
    scripted::{Answer, Calls, Expectation, Strictness},
};
use http::StatusCode;
use serde_json::json;
use tokio_util::io::ReaderStream;

/// What's in the uploaded file, including a line that looks like one of the form's own.
const TABLE: &str = "station,reading\r\n--North\r\n\r\n,1.5\n";

/// A resource as a site returns it.
fn resource() -> Answer {
    Answer::result(json(&json!({
        "id": "a1b2", "package_id": "air", "url": "readings.csv", "format": "CSV", "hash": "", "state": "active",
    })))
}

/// The file, read a few bytes at a time.
fn stream(content: &'static str) -> FileStream {
    let size = content.len().try_into().unwrap();
    FileStream::new("read \"ings\".csv", size, ReaderStream::with_capacity(content.as_bytes(), 3))
}

#[tokio::test]
async fn an_uploaded_file_is_compared_by_its_argument_its_name_and_its_content() {
    let draft = ResourceDraft::builder().name("100 % čaj").build();
    let create = ResourceCreate::builder("air", &draft).upload(Upload::new("read \"ings\".csv", TABLE)).build();
    for strictness in [Strictness::Partial, Strictness::Exact] {
        let script = script([Expectation::of(&create).answer(resource()).strictness(strictness)]);
        let client = client(&script);
        let resources = client.resources();
        let whole = resources.create("air", &draft).upload(Upload::new("read \"ings\".csv", TABLE));
        assert_eq!(whole.send().await.unwrap().id.as_str(), "a1b2");
        resources.create("air", &draft).send_streaming(stream(TABLE)).await.unwrap();
        script.verify().unwrap();

        let other_name = resources.create("air", &draft).upload(Upload::new("other.csv", TABLE)).send().await;
        let other_content = resources.create("air", &draft).send_streaming(stream("a,b\n")).await;
        let no_file = resources.create("air", &draft).send().await;
        assert!(other_name.is_err() && other_content.is_err() && no_file.is_err(), "{strictness:?}");
        assert_eq!(script.verify().unwrap_err().requests.len(), 3);
    }
}

#[tokio::test]
async fn a_file_that_ends_too_early_is_an_error_of_the_transport() {
    let draft = ResourceDraft::builder().name("a").build();
    let create = ResourceCreate::builder("air", &draft).build();
    let script = script([Expectation::of(&create).answer(resource()).calls(Calls::Any)]);
    let short = FileStream::new("a.csv", 100, ReaderStream::new(TABLE.as_bytes()));
    let failed = client(&script).resources().create("air", &draft).send_streaming(short).await;
    assert!(matches!(failed, Err(ClientError::Transport(_))));
    assert!(script.received().is_empty());
}

#[tokio::test]
async fn a_file_is_downloaded_whole_and_piece_by_piece() {
    let file = ResourceDownload::new("air", "a1b2");
    let script = script([Expectation::of_download(&file).answer(Answer::file(TABLE)).calls(Calls::Exactly(2))]);
    let client = client(&script);
    let whole = client.resources().download("air", "a1b2").send().await.unwrap();
    assert_eq!(whole.content, TABLE);
    let mut stream = client.resources().download("air", "a1b2").stream().await.unwrap();
    let mut content = Vec::new();
    while let Some(piece) = stream.next().await {
        content.extend_from_slice(&piece.unwrap());
    }
    assert_eq!(content, TABLE.as_bytes());
    script.verify().unwrap();
}

#[tokio::test]
async fn the_parameters_of_a_download_are_compared_as_the_arguments_of_a_call() {
    let east = || field("station").is("East");
    let dump = DatastoreDump::builder("a1b2").format(DumpFormat::Tsv).filters(east()).build();
    for (strictness, more) in [(Strictness::Partial, true), (Strictness::Exact, false)] {
        let script = script([Expectation::of_download(&dump).answer(Answer::file("a\n")).strictness(strictness)]);
        let client = client(&script);
        let table = || DatastoreDump::builder("a1b2").format(DumpFormat::Tsv).filters(east());
        assert!(client.datastore().dump(table().build()).send().await.is_ok());
        assert_eq!(client.datastore().dump(table().limit(5).build()).send().await.is_ok(), more, "{strictness:?}");
        let refused = client.datastore().dump(DatastoreDump::builder("a1b2").build()).send().await.unwrap_err();
        let ClientError::Response(error) = refused else {
            panic!("{refused:?}");
        };
        assert_eq!(error.response().status(), StatusCode::BAD_REQUEST);
    }
}
