//! Gives a recorded answer to the crate, as if it had come straight from a site.

use crate::{
    form,
    operations::profile,
    recorded::{Exchange, recorded},
    release::supported,
};
use bytes::Bytes;
use ckan::{
    client::{Client, Transport},
    http::{Answered, ApiEndpoint, ResponseError, Upload, decode, operation::Operation},
};
use http::{HeaderName, Request, Response};
use jiff::{Timestamp, civil::DateTime};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::{convert::Infallible, future::ready, sync::Mutex};

/// The address that the recorded paths are under.
const BASE: &str = "https://data.example.org";

/// The recorded answer, turned back into the response it was.
pub(crate) fn response(exchange: &Exchange) -> Response<Bytes> {
    let recorded = &exchange.response;
    let body = recorded.text.clone().unwrap_or_else(|| recorded.body.to_string());
    Response::builder()
        .status(recorded.status)
        .header("content-type", &recorded.content_type)
        .body(body.into())
        .unwrap()
}

/// What `operation` reads from a recorded answer to it.
pub(crate) fn read<O: Operation>(operation: &O, exchange: &Exchange) -> Result<Answered<O::Output>, ResponseError> {
    assert_eq!(
        exchange.action.as_deref(),
        Some(operation.action().as_str()),
        "the answer is one to the operation"
    );
    decode(operation, response(exchange))
}

/// The exchange `name` from each release that has it, oldest first.
pub(crate) fn exchanges(name: &str) -> Vec<Exchange> {
    let exchanges: Vec<Exchange> = supported().iter().filter_map(|release| recorded(&release.name).remove(name)).collect();
    assert!(!exchanges.is_empty(), "{name} is not recorded");
    exchanges
}

/// The image the recorder uploads.
pub(crate) fn image() -> Upload {
    const START: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89";
    Upload::new("logo.png", START)
}

/// The text at a JSON pointer in a recorded request.
pub(crate) fn sent<'exchange>(exchange: &'exchange Exchange, pointer: &str) -> &'exchange str {
    exchange.request.pointer(pointer).and_then(Value::as_str).unwrap()
}

/// The same JSON, with every time the way the crate writes it. CKAN writes a fraction of a second with six digits, and
/// the crate leaves off the zeros at the end. A time with an offset is written in UTC.
fn with_short_times(json: &Value) -> Value {
    let short = |text: &str| {
        let with_offset = text.parse::<Timestamp>().map(|time| time.to_string());
        with_offset.or_else(|_| text.parse::<DateTime>().map(|time| time.to_string()))
    };
    match json {
        Value::String(text) => short(text).map_or_else(|_| json.clone(), Value::from),
        Value::Array(items) => items.iter().map(with_short_times).collect(),
        Value::Object(members) => members.iter().map(|(name, value)| (name.clone(), with_short_times(value))).collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) => json.clone(),
    }
}

/// Checks that reading a recorded document didn't lose or change anything, whatever the crate knows about it.
pub(crate) fn assert_whole<D: Serialize>(document: &D, recorded: &Value) {
    // If the crate doesn't know a field, a time in it stays the way CKAN writes it.
    let written = with_short_times(&serde_json::to_value(document).unwrap());
    assert_eq!(written, with_short_times(recorded));
}

/// The same JSON, without the members that are `null`.
fn without_nulls(json: &Value) -> Value {
    match json {
        Value::Array(items) => items.iter().map(without_nulls).collect(),
        Value::Object(members) => {
            let kept = members.iter().filter(|(_, value)| !value.is_null());
            kept.map(|(name, value)| (name.clone(), without_nulls(value))).collect()
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => json.clone(),
    }
}

/// Checks the same as [`assert_whole`], for a document where `null` and a missing field mean the same thing.
pub(crate) fn assert_whole_but_for_nulls<D: Serialize>(document: &D, recorded: &Value) {
    let written = with_short_times(&serde_json::to_value(document).unwrap());
    assert_eq!(without_nulls(&written), without_nulls(&with_short_times(recorded)));
}

/// Whether everything in `written` is in `recorded` too: each member of an object, and each item of a list in its
/// place. The recorded one can say more.
fn is_within(written: &Value, recorded: &Value) -> bool {
    match (written, recorded) {
        (Value::Object(written), Value::Object(recorded)) => written
            .iter()
            .all(|(name, value)| recorded.get(name).is_some_and(|recorded| is_within(value, recorded))),
        (Value::Array(written), Value::Array(recorded)) => {
            written.len() == recorded.len() && written.iter().zip(recorded).all(|(written, recorded)| is_within(written, recorded))
        }
        (written, recorded) => written == recorded,
    }
}

/// Checks that a document the client writes says nothing about the record that the site didn't return.
pub(crate) fn assert_within<D: Serialize>(document: &D, recorded: &Value) {
    let written = serde_json::to_value(document).unwrap();
    assert!(is_within(&written, recorded), "{written} says more than {recorded}");
}

/// Checks that `operation` writes the request of a recorded success, and returns what it reads from the answer.
pub(crate) fn replayed<O: Operation>(operation: &O, exchange: &Exchange) -> O::Output {
    assert_request(operation, exchange);
    read(operation, exchange)
        .unwrap_or_else(|error| panic!("{}: {error:?}", exchange.release))
        .result
}

/// Checks that `operation` writes the request that was recorded.
///
/// When a call has a file, the recorder sends the arguments next to it as fields of a form, while the crate sends them
/// as JSON in a single field. CKAN makes the same of both. All the recorded ones are texts, which are the same either
/// way.
pub(crate) fn assert_request<O: Operation>(operation: &O, exchange: &Exchange) {
    let release = supported().into_iter().find(|release| release.name == exchange.release).unwrap();
    let endpoint = ApiEndpoint::builder()
        .base_url(BASE.parse().unwrap())
        .profile(profile(&release))
        .build()
        .unwrap();
    let request = endpoint.request(operation).unwrap();
    let mut names: Vec<_> = request.headers().keys().map(HeaderName::as_str).collect();
    names.sort_unstable();
    assert_eq!(request.method(), "POST");
    assert_eq!(request.uri().path(), exchange.request["path"]);
    assert_eq!(request.uri().query(), None);
    assert_eq!(names, ["accept", "content-type"]);
    assert_eq!(request.headers()["accept"], "application/json");
    let (arguments, files) = form::sent(&request);
    let Some(form) = exchange.request["form"].as_object() else {
        assert_eq!((arguments, files.len()), (with_short_times(&exchange.request["body"]), 0));
        return;
    };
    let (sent_files, sent): (Map<String, Value>, Map<String, Value>) = form.clone().into_iter().partition(|(_, value)| value.is_object());
    assert_eq!(arguments, Value::Object(sent));
    let files = files.into_iter().map(|file| {
        // The recorder writes each byte as a character.
        let content: String = file.content.into_iter().map(char::from).collect();
        (
            file.argument,
            json!({ "filename": file.name, "media_type": file.media_type, "content": content }),
        )
    });
    assert_eq!(files.collect::<Map<_, _>>(), sent_files);
}

/// A transport that answers every request with the same recorded answer, and keeps the requests.
#[derive(Debug)]
pub(crate) struct Replay {
    response: Response<Bytes>,
    requests: Mutex<Vec<Request<Bytes>>>,
}

impl Replay {
    /// A client for a site that always gives the recorded answer.
    pub(crate) fn client(exchange: &Exchange) -> (Client<&'static Replay>, &'static Replay) {
        let replay: &Replay = Box::leak(Box::new(Replay {
            response: response(exchange),
            requests: Mutex::default(),
        }));
        let client = Client::builder().base_url(BASE.parse().unwrap()).transport(replay).build().unwrap();
        (client, replay)
    }

    /// The requests received so far.
    pub(crate) fn requests(&self) -> Vec<Request<Bytes>> {
        self.requests.lock().unwrap().clone()
    }
}

impl Transport for Replay {
    type Error = Infallible;

    fn send(&self, request: Request<Bytes>) -> impl Future<Output = Result<Response<Bytes>, Infallible>> {
        self.requests.lock().unwrap().push(request);
        ready(Ok(self.response.clone()))
    }
}
