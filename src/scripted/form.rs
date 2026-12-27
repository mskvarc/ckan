//! Reads the form that carries a call with a file.

use crate::model::RawJson;
use bytes::Bytes;
use jstrict::Value as Json;
use mediatype::{MediaTypeBuf, ReadParams, names};

/// What separates the head of a part from its content.
const HEAD_END: &[u8] = b"\r\n\r\n";

/// The form that carries a call with a file.
#[derive(Debug)]
pub(super) struct Form {
    /// The arguments that go with the files.
    pub(super) arguments: Json,
    /// The files.
    pub(super) files: Vec<File>,
}

/// A file in a form.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct File {
    /// The argument it's for.
    argument: String,
    /// Its name.
    name: String,
    /// What's in it.
    content: Bytes,
}

impl Form {
    /// Reads a form the way the crate writes it: the arguments are the JSON in the first field's name, and every other
    /// part is a file. For any other body it returns `None`.
    pub(super) fn read(media_type: &MediaTypeBuf, body: &Bytes) -> Option<Form> {
        let boundary = media_type.get_param(names::BOUNDARY)?.unquoted_str().into_owned();
        let separator = format!("\r\n--{boundary}");
        let mut parts = Vec::new();
        let mut rest = body.slice_ref(body.strip_prefix(separator.trim_start().as_bytes())?);
        while rest.starts_with(b"\r\n") {
            let end = position(&rest, separator.as_bytes())?;
            let part = rest.slice(..end);
            let head = position(&part, HEAD_END)?;
            parts.push((str::from_utf8(&part[..head]).ok()?.to_owned(), part.slice(head + HEAD_END.len()..)));
            rest = rest.slice(end + separator.len()..);
        }
        let mut parts = parts.into_iter();
        let (arguments, _) = parts.next()?;
        Some(Form {
            arguments: parameter(&arguments, "name")?.parse::<RawJson>().ok()?.into_json(),
            files: parts
                .map(|(head, content)| {
                    Some(File {
                        argument: parameter(&head, "name")?,
                        name: parameter(&head, "filename")?,
                        content,
                    })
                })
                .collect::<Option<_>>()?,
        })
    }
}

/// Where `wanted` starts in `bytes`.
fn position(bytes: &[u8], wanted: &[u8]) -> Option<usize> {
    bytes.windows(wanted.len()).position(|window| window == wanted)
}

/// Returns a parameter from the head of a part, without its quotation marks and their escapes.
fn parameter(head: &str, name: &str) -> Option<String> {
    let (_, quoted) = head.split_once(&format!("; {name}=\""))?;
    let mut value = String::new();
    let mut characters = quoted.chars();
    loop {
        match characters.next()? {
            '"' => return Some(value),
            '\\' => value.push(characters.next()?),
            other => value.push(other),
        }
    }
}
