//! What a scripted site answers.

use crate::{
    http::{ActionError, ActionErrorKind, ErrorPath, ValidationErrors},
    model::RawJson,
};
use bytes::Bytes;
use http::{HeaderValue, Response, StatusCode, Uri, header::CONTENT_TYPE};
use jstrict::{Object, Value as Json};

/// The media type of an Action API answer, as CKAN writes it.
const JSON: HeaderValue = HeaderValue::from_static("application/json;charset=utf-8");
/// The media type CKAN gives a file.
const FILE: HeaderValue = HeaderValue::from_static("application/octet-stream");

/// What a scripted site answers to a call or a download.
///
/// ```
/// use ckan::{http::ActionErrorKind, model::RawJson, scripted::Answer};
///
/// let names = Answer::result(RawJson::try_new(&["air-quality-2025", "rivers"])?);
/// let deleted = Answer::done();
/// let refused = Answer::error(ActionErrorKind::Authorization, "Access denied");
/// let invalid = Answer::invalid([("name", "That URL is already in use.")]);
/// # let _ = (names, deleted, refused, invalid);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Answer(Content);

/// The kinds of answers.
#[derive(Debug, Clone)]
enum Content {
    /// The call succeeds with this result.
    Result(RawJson),
    /// The call fails with this error.
    Error(ActionError),
    /// Any response.
    Response(Response<Bytes>),
}

impl Answer {
    /// Makes the call succeed with `result`, the JSON a site sends under `result`.
    ///
    /// You can pass a text, a number or a `bool` as it is, and [`RawJson::try_new`] makes a result out of anything that
    /// can be written as JSON.
    #[must_use]
    pub fn result(result: impl Into<RawJson>) -> Answer {
        Answer(Content::Result(result.into()))
    }

    /// Makes the call succeed with nothing to say, as a deletion does.
    #[must_use]
    pub const fn done() -> Answer {
        Answer(Content::Result(RawJson::from_json(Json::Null)))
    }

    /// Makes the call fail with an error of this `kind`, and `message` is what the site says about it. The response has
    /// the status CKAN gives errors of that kind.
    #[must_use]
    pub fn error(kind: ActionErrorKind, message: impl Into<String>) -> Answer {
        Answer(Content::Error(ActionError::new(kind, Some(message.into()))))
    }

    /// Makes the site refuse the arguments, with something to say against each of `fields`.
    ///
    /// Give a field by its name, or by the path to it in a document:
    ///
    /// ```
    /// use ckan::{
    ///     http::{ErrorPath, ErrorSegment},
    ///     scripted::Answer,
    /// };
    ///
    /// let segments: [ErrorSegment; 3] = ["resources".into(), 1.into(), "size".into()];
    /// let invalid = Answer::invalid([(ErrorPath::from_iter(segments), "Invalid integer")]);
    /// # let _ = invalid;
    /// ```
    #[must_use]
    pub fn invalid<P: Into<ErrorPath>, M: Into<String>>(fields: impl IntoIterator<Item = (P, M)>) -> Answer {
        let errors = ValidationErrors::from_iter(fields);
        Answer(Content::Error(ActionError::new(ActionErrorKind::Validation(errors), None)))
    }

    /// Answers a download with a file that has this content.
    #[must_use]
    pub fn file(content: impl Into<Bytes>) -> Answer {
        Answer(Content::Response(with_type(FILE, content.into())))
    }

    /// Answers with any response, such as a firewall's page. It isn't checked, so it can be one that no client can
    /// read.
    #[must_use]
    pub const fn response(response: Response<Bytes>) -> Answer {
        Answer(Content::Response(response))
    }

    /// Writes the response to a request to `address`.
    pub(super) fn written_for(self, address: &Uri) -> Response<Bytes> {
        let (status, name, value) = match self.0 {
            Content::Result(result) => (StatusCode::OK, "result", result.into_json()),
            Content::Error(error) => (status_of(&error.kind), "error", Json::Object(error.to_object())),
            Content::Response(response) => return response,
        };
        let mut envelope = Object::new();
        envelope.push("help", help(address));
        envelope.push("success", status.is_success());
        envelope.push(name, value);
        let body = RawJson::from_json(Json::Object(envelope)).to_string();
        let mut response = with_type(JSON, body.into());
        *response.status_mut() = status;
        response
    }
}

/// What a site answers to a request the script doesn't expect: the bare text CKAN uses to refuse an action it doesn't
/// have.
pub(super) fn unexpected() -> Response<Bytes> {
    let mut response = with_type(JSON, Bytes::from_static(br#""Bad request - the script does not expect this request""#));
    *response.status_mut() = StatusCode::BAD_REQUEST;
    response
}

/// Returns a response with `body` and the media type `media_type`.
fn with_type(media_type: HeaderValue, body: Bytes) -> Response<Bytes> {
    let mut response = Response::new(body);
    response.headers_mut().insert(CONTENT_TYPE, media_type);
    response
}

/// Where CKAN says you'll find the description of the action at `address`.
fn help(address: &Uri) -> String {
    let address = address.to_string();
    let (actions, name) = address.rsplit_once('/').unwrap_or_default();
    format!("{actions}/help_show?name={name}")
}

/// The status CKAN answers with for an error of this `kind`.
const fn status_of(kind: &ActionErrorKind) -> StatusCode {
    match kind {
        ActionErrorKind::Validation(_) | ActionErrorKind::Search => StatusCode::CONFLICT,
        ActionErrorKind::Integrity | ActionErrorKind::SearchQuery => StatusCode::BAD_REQUEST,
        ActionErrorKind::Authorization => StatusCode::FORBIDDEN,
        ActionErrorKind::NotFound => StatusCode::NOT_FOUND,
        ActionErrorKind::SearchIndex | ActionErrorKind::SearchConnection | ActionErrorKind::Internal | ActionErrorKind::Other(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
