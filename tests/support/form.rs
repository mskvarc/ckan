//! Reads the form that carries a call with a file, without using any of the crate's code.

use http::Request;
use serde_json::Value;

/// A file in a form.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct File {
    /// The argument it's for.
    pub(crate) argument: String,
    pub(crate) name: String,
    pub(crate) media_type: String,
    pub(crate) content: Vec<u8>,
}

/// A call's arguments, and the files that come with them.
pub(crate) fn sent<B: AsRef<[u8]>>(request: &Request<B>) -> (Value, Vec<File>) {
    let media_type = request.headers()["content-type"].to_str().unwrap();
    let body = request.body().as_ref();
    let Some(boundary) = media_type.strip_prefix("multipart/form-data; boundary=") else {
        assert_eq!(media_type, "application/json");
        return (serde_json::from_slice(body).unwrap(), Vec::new());
    };
    let parts = parts(body, boundary);
    let [(head, value), files @ ..] = parts.as_slice() else {
        panic!("the form has no part");
    };
    // CKAN's `_get_request_data` reads a form this way when it has a single field and that field is `1`.
    assert_eq!(*value, b"1");
    let arguments = serde_json::from_str(&parameter(head, "name")).unwrap();
    let files = files.iter().map(|(head, content)| File {
        argument: parameter(head, "name"),
        name: parameter(head, "filename"),
        media_type: head.rsplit_once("content-type: ").unwrap().1.to_owned(),
        content: content.to_vec(),
    });
    (arguments, files.collect())
}

/// The head and the content of each part.
fn parts<'body>(body: &'body [u8], boundary: &str) -> Vec<(&'body str, &'body [u8])> {
    let separator = format!("\r\n--{boundary}");
    let mut rest = body.strip_prefix(&separator.as_bytes()[2..]).expect("the form starts with its boundary");
    let mut parts = Vec::new();
    while let Some(part) = rest.strip_prefix(b"\r\n") {
        let end = find(part, separator.as_bytes()).expect("each part ends with the boundary");
        let head = find(&part[..end], b"\r\n\r\n").expect("each part has a head");
        parts.push((str::from_utf8(&part[..head]).unwrap(), &part[head + 4..end]));
        rest = &part[end + separator.len()..];
    }
    assert_eq!(rest, b"--\r\n");
    parts
}

fn find(text: &[u8], wanted: &[u8]) -> Option<usize> {
    text.windows(wanted.len()).position(|window| window == wanted)
}

/// A parameter from the head of a part, without its quotation marks and their escapes.
fn parameter(head: &str, name: &str) -> String {
    let (_, quoted) = head.split_once(&format!("; {name}=\"")).unwrap();
    let mut value = String::new();
    let mut characters = quoted.chars();
    loop {
        match characters.next().expect("the parameter ends") {
            '"' => return value,
            '\\' => value.push(characters.next().expect("something is escaped")),
            other => value.push(other),
        }
    }
}
