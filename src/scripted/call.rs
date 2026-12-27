//! A request in the form it's compared in.

use crate::{
    model::RawJson,
    scripted::{
        Strictness,
        form::{File, Form},
    },
};
use bytes::Bytes;
use http::{Method, Request, header::CONTENT_TYPE};
use jstrict::{Object, Value as Json};
use mediatype::MediaTypeBuf;
use url::form_urlencoded;

/// A request in the form it's compared in: what it asks for, without how that's written.
#[derive(Debug)]
pub(super) struct Call {
    /// The method.
    method: Method,
    /// The path, including the one the site is mounted at.
    path: String,
    /// A download's parameters, sorted.
    parameters: Vec<(String, String)>,
    /// An action's arguments, or `None` when there are none or they can't be read.
    arguments: Option<Json>,
    /// The uploaded files.
    files: Vec<File>,
}

impl Call {
    /// Reads a request.
    pub(super) fn of(request: &Request<Bytes>) -> Call {
        let query = request.uri().query().unwrap_or_default();
        let mut parameters: Vec<(String, String)> = form_urlencoded::parse(query.as_bytes()).into_owned().collect();
        parameters.sort();
        let parameters = parameters;
        let form = content_of(request);
        let (arguments, files) = form.map_or((None, Vec::new()), |form| (Some(form.arguments), form.files));
        Call {
            // Cloned because the request is kept as it was received.
            method: request.method().clone(),
            path: request.uri().path().to_owned(),
            parameters,
            arguments,
            files,
        }
    }

    /// Whether `received` follows this call.
    pub(super) fn is_followed_by(&self, received: &Call, strictness: Strictness) -> bool {
        let same_size = match strictness {
            Strictness::Partial => true,
            Strictness::Exact => self.size() == received.size(),
        };
        same_size
            && (&self.method, &self.path) == (&received.method, &received.path)
            && self.parameters.iter().all(|parameter| received.parameters.contains(parameter))
            && self.files.iter().all(|file| received.files.contains(file))
            && includes(received.arguments.as_ref(), self.arguments.as_ref())
    }

    /// How many parameters, files and arguments there are.
    fn size(&self) -> (usize, usize, usize) {
        let arguments = self.arguments.as_ref().and_then(Json::as_object);
        (self.parameters.len(), self.files.len(), arguments.map_or(0, Object::len))
    }
}

/// The arguments and files in a request's body, or `None` when it has none that can be read.
fn content_of(request: &Request<Bytes>) -> Option<Form> {
    let media_type: MediaTypeBuf = request.headers().get(CONTENT_TYPE)?.to_str().ok()?.parse().ok()?;
    Form::read(&media_type, request.body()).or_else(|| {
        Some(Form {
            arguments: RawJson::from_bytes(request.body()).ok()?.into_json(),
            files: Vec::new(),
        })
    })
}

/// Whether `received` has every argument of `expected`, with the same value.
fn includes(received: Option<&Json>, expected: Option<&Json>) -> bool {
    match (received, expected) {
        (Some(Json::Object(received)), Some(Json::Object(expected))) => {
            expected.iter().all(|(name, expected)| received.get_all(name).any(|value| value == expected))
        }
        (Some(received), Some(expected)) => received == expected,
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
    }
}
