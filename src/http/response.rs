//! Reading a response: the result of a call, or what went wrong.

use crate::{
    http::{ActionError, ActionErrorKind, Answered, ChangedEntities, operation::Operation},
    model::{InvalidJson, RawJson, ShapeError},
};
use bytes::Bytes;
use http::{
    HeaderMap,
    HeaderName,
    Response,
    StatusCode,
    header::{CONTENT_TYPE, LOCATION},
};
use jstrict::{Object, Value as Json};
use mediatype::MediaTypeBuf;
use std::str::FromStr;
use url::Url;

/// Why a response isn't the result of the call.
///
/// Every variant keeps the response it got, and [`response`](Self::response) returns it. `Debug` shows only its status
/// and size, because a body can be a long page or hold something you sent.
#[derive(derive_more::Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ResponseError {
    /// The action answered with an error.
    #[error("the action failed with status {}", response.status())]
    Action {
        /// The error.
        #[source]
        error: Box<ActionError>,
        /// The response as it was received.
        #[debug("{} with {} bytes", response.status(), response.body().len())]
        response: Box<Response<Bytes>>,
    },
    /// CKAN didn't take the request for a call: either it doesn't have the action, or it can't read the arguments. It
    /// says so in a text, and the wording differs between releases and sites.
    #[error("the site did not accept the request: {message}")]
    BadRequest {
        /// The text.
        message: String,
        /// The response as it was received.
        #[debug("{} with {} bytes", response.status(), response.body().len())]
        response: Box<Response<Bytes>>,
    },
    /// The answer isn't one CKAN gives to a call. It can be the page of a firewall or a proxy, for example, or a body
    /// that ends too early.
    #[error("the answer with status {} is not one of the CKAN API", response.status())]
    NotCkan {
        /// The media type the answer says it has.
        media_type: Option<MediaTypeBuf>,
        /// What's wrong with the body.
        #[source]
        source: BodyError,
        /// The response as it was received.
        #[debug("{} with {} bytes", response.status(), response.body().len())]
        response: Box<Response<Bytes>>,
    },
    /// The site redirects the call and the client doesn't follow. The address may be on another origin, which must get
    /// neither the token nor the arguments, or it may be missing or not a web address. The client also stops when the
    /// site redirects too often, or with a kind of redirect that can't repeat the call, such as a 303. If the site has
    /// moved, use its new address.
    #[error("the site redirects the call{}", location.as_ref().map(|location| format!(" to {location}")).unwrap_or_default())]
    Redirect {
        /// The address, if the site gives an absolute one.
        location: Option<Url>,
        /// The response as it was received.
        #[debug("{} with {} bytes", response.status(), response.body().len())]
        response: Box<Response<Bytes>>,
    },
    /// The site answered the request for a file with something else, such as its page for a file it doesn't have or
    /// won't show you. A long page is cut off.
    #[error("the site does not send the file, and answers with status {}", response.status())]
    NoFile {
        /// The response as it was received.
        #[debug("{} with {} bytes", response.status(), response.body().len())]
        response: Box<Response<Bytes>>,
    },
    /// The call succeeded, but its result isn't what the action returns.
    #[error("the result of the action has an unexpected shape")]
    Result {
        /// What's missing or has the wrong type.
        #[source]
        source: ShapeError,
        /// The response as it was received.
        #[debug("{} with {} bytes", response.status(), response.body().len())]
        response: Box<Response<Bytes>>,
    },
}

/// Why a body isn't an answer from CKAN.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum BodyError {
    /// The body is empty.
    #[error("the body is empty")]
    Empty,
    /// The body isn't JSON.
    #[error("the body is not JSON")]
    Json(#[from] InvalidJson),
    /// The body is JSON, but neither a result nor an error.
    #[error("the body has neither a result nor an error")]
    NoEnvelope,
}

impl ResponseError {
    /// The response as it was received.
    #[must_use]
    pub fn response(&self) -> &Response<Bytes> {
        match self {
            Self::Action { response, .. }
            | Self::BadRequest { response, .. }
            | Self::NotCkan { response, .. }
            | Self::Redirect { response, .. }
            | Self::NoFile { response }
            | Self::Result { response, .. } => response,
        }
    }

    /// The error the action answered with, if it did.
    #[must_use]
    pub fn action_error(&self) -> Option<&ActionError> {
        match self {
            Self::Action { error, .. } => Some(error),
            Self::BadRequest { .. } | Self::NotCkan { .. } | Self::Redirect { .. } | Self::NoFile { .. } | Self::Result { .. } => None,
        }
    }

    /// Whether the caller isn't allowed to make the call, because the action says so or a firewall in front of the site
    /// does.
    pub(crate) fn is_refusal(&self) -> bool {
        match self {
            Self::Action { error, .. } => error.kind == ActionErrorKind::Authorization,
            Self::NotCkan { response, .. } => matches!(response.status(), StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN),
            Self::BadRequest { .. } | Self::Redirect { .. } | Self::NoFile { .. } | Self::Result { .. } => false,
        }
    }
}

/// What a body holds.
enum Envelope {
    /// The result of a call, and what CKAN sent along with it.
    Success {
        result: RawJson,
        help: Option<Url>,
        changed_entities: Option<ChangedEntities>,
    },
    /// The error from an action.
    Failure(ActionError),
    /// The text CKAN refuses a request with.
    Refusal(String),
}

/// Reads the response to a call of `operation`, however you got it.
///
/// ```
/// use bytes::Bytes;
/// use ckan::http::{decode, operation::StatusShow};
/// use http::Response;
///
/// # let body = concat!(
/// #     r#"{"help": "https://data.example.org/api/3/action/help_show?name=status_show", "success": true, "#,
/// #     r#""result": {"site_title": "Open data", "site_description": "", "site_url": "https://data.example.org", "#,
/// #     r#""locale_default": "en", "extensions": ["activity"], "ckan_version": "2.11.3"}}"#
/// # );
/// let response = Response::new(Bytes::from(body));
/// let answered = decode(&StatusShow::builder().build(), response)?;
/// assert_eq!(answered.result.site_title, "Open data");
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// Returns [`ResponseError`] when the response isn't the result of the call.
pub fn decode<O: Operation + ?Sized>(operation: &O, response: Response<Bytes>) -> Result<Answered<O::Output>, ResponseError> {
    if response.status().is_redirection() {
        return Err(not_followed(response));
    }
    match read_envelope(response.status(), response.body()) {
        Ok(Envelope::Success {
            result,
            help,
            changed_entities,
        }) => match operation.read(result) {
            Ok(result) => Ok(Answered {
                result,
                help,
                changed_entities,
                head: response.into_parts().0,
            }),
            Err(source) => Err(ResponseError::Result {
                source,
                response: Box::new(response),
            }),
        },
        Ok(Envelope::Failure(error)) => Err(ResponseError::Action {
            error: Box::new(error),
            response: Box::new(response),
        }),
        Ok(Envelope::Refusal(message)) => Err(ResponseError::BadRequest {
            message,
            response: Box::new(response),
        }),
        Err(source) => Err(ResponseError::NotCkan {
            media_type: typed_header(response.headers(), &CONTENT_TYPE),
            source,
            response: Box::new(response),
        }),
    }
}

/// The error for a response that should have been a file but isn't.
pub(crate) fn no_file(response: Response<Bytes>) -> ResponseError {
    if response.status().is_redirection() {
        not_followed(response)
    } else {
        ResponseError::NoFile { response: Box::new(response) }
    }
}

/// The error for a redirect that the client doesn't follow.
fn not_followed(response: Response<Bytes>) -> ResponseError {
    ResponseError::Redirect {
        location: typed_header(response.headers(), &LOCATION),
        response: Box::new(response),
    }
}

/// Reads a header into a type. It's `None` when the header is missing or doesn't hold such a value.
pub(crate) fn typed_header<T: FromStr>(headers: &HeaderMap, name: &HeaderName) -> Option<T> {
    headers.get(name)?.to_str().ok()?.parse().ok()
}

/// Reads a body by its shape. The status only helps to tell a success or a refused request from a body that merely
/// looks like one: each error comes with several statuses, and a status with several errors.
fn read_envelope(status: StatusCode, body: &[u8]) -> Result<Envelope, BodyError> {
    if body.iter().all(u8::is_ascii_whitespace) {
        return Err(BodyError::Empty);
    }
    match RawJson::from_bytes(body)?.into_json() {
        Json::Object(members) => read_members(status, members).ok_or(BodyError::NoEnvelope),
        Json::String(message) if status == StatusCode::BAD_REQUEST => Ok(Envelope::Refusal(message.into())),
        Json::Null | Json::Bool(_) | Json::Number(_) | Json::String(_) | Json::Array(_) => Err(BodyError::NoEnvelope),
    }
}

/// Reads the members of an envelope, or returns `None` when they're neither a result nor an error.
fn read_members(status: StatusCode, members: Object) -> Option<Envelope> {
    let mut success = None;
    let mut result = None;
    let mut error = None;
    let mut help = None;
    let mut changed_entities = None;
    for (name, value) in members {
        match (name.as_str(), value) {
            ("success", value) => success = value.as_bool(),
            ("result", value) => result = Some(RawJson::from_json(value)),
            ("error", Json::Object(members)) => error = Some(members),
            ("help", value) => help = value.as_str().and_then(|help| help.parse().ok()),
            // Read leniently, because the call succeeded whatever else is in the envelope.
            ("changed_entities", value) => changed_entities = RawJson::from_json(value).read().ok(),
            _ => {}
        }
    }
    match (success?, result, error) {
        (true, Some(result), _) if status.is_success() => Some(Envelope::Success {
            result,
            help,
            changed_entities,
        }),
        (false, _, Some(error)) => Some(Envelope::Failure(ActionError::from_object(error))),
        (true | false, _, _) => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        http::{ActionErrorKind, Answered, BodyError, ResponseError, decode, operation::StatusShow},
        model::{InvalidJson, RecordId, SiteStatus},
    };
    use bytes::Bytes;
    use http::{Response, StatusCode, Version, header::RETRY_AFTER};

    /// A success, the way CKAN writes it.
    const SUCCESS: &str = concat!(
        r#"{"help": "https://data.example.org/api/3/action/help_show?name=status_show", "success": true, "#,
        r#""result": {"site_title": "Open data", "site_description": "", "site_url": "https://data.example.org", "#,
        r#""locale_default": "en", "extensions": []}, "changed_entities": {"packages": ["a", "b"]}}"#
    );

    fn answer(status: u16, body: &str) -> Result<Answered<SiteStatus>, ResponseError> {
        let response = Response::builder().status(status).body(Bytes::copy_from_slice(body.as_bytes())).unwrap();
        decode(&StatusShow::builder().build(), response)
    }

    /// What's wrong with a body that isn't an answer from CKAN.
    fn fault(status: u16, body: &str) -> BodyError {
        match answer(status, body).map(|_| ()) {
            Err(ResponseError::NotCkan { source, .. }) => source,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_success_comes_with_what_is_written_beside_it_and_the_head_of_the_response() {
        let mut response = Response::new(Bytes::from_static(SUCCESS.as_bytes()));
        *response.version_mut() = Version::HTTP_2;
        response.headers_mut().insert(RETRY_AFTER, 5.into());
        let answered = decode(&StatusShow::builder().build(), response).unwrap();
        assert_eq!(answered.result.site_title, "Open data");
        assert_eq!(answered.help.unwrap().path(), "/api/3/action/help_show");
        let changed = answered.changed_entities.unwrap();
        assert_eq!(changed.of("packages").iter().map(RecordId::as_str).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(changed.of("resources"), []);
        assert_eq!(changed.iter().count(), 1);
        assert_eq!((answered.head.status, answered.head.version), (StatusCode::OK, Version::HTTP_2));
        assert_eq!(answered.head.headers[RETRY_AFTER], "5");
    }

    #[test]
    fn what_is_written_beside_a_result_never_makes_it_an_error() {
        let odd = SUCCESS
            .replace(r#"{"packages": ["a", "b"]}"#, "7")
            .replace("https://data.example.org/api", "no address");
        let answered = answer(200, &odd).unwrap();
        assert_eq!((answered.help, answered.changed_entities), (None, None));
    }

    #[test]
    fn an_empty_body_is_no_answer_of_ckan_whatever_its_status() {
        for status in [200, 204, 400, 403, 502] {
            assert_eq!(fault(status, ""), BodyError::Empty, "{status}");
            assert_eq!(fault(status, " \r\n"), BodyError::Empty, "{status}");
        }
    }

    #[test]
    fn a_body_that_ends_too_early_is_no_answer_of_ckan() {
        for end in [1, 20, SUCCESS.len() / 2, SUCCESS.len() - 1] {
            let position = end;
            assert_eq!(fault(200, &SUCCESS[..end]), BodyError::Json(InvalidJson::Syntax { position }));
        }
    }

    #[test]
    fn json_that_is_neither_a_result_nor_an_error_is_no_answer_of_ckan() {
        let table = [
            (200, "[]"),
            (200, "null"),
            (200, r#""Not found""#),
            (403, r#""Forbidden""#),
            (200, "{}"),
            (200, r#"{"success": true}"#),
            (200, r#"{"success": "true", "result": {}}"#),
            (500, r#"{"success": true, "result": {}}"#),
            (500, r#"{"success": false, "error": "it broke"}"#),
            (404, r#"{"error": {"code": 404}}"#),
        ];
        for (status, body) in table {
            assert_eq!(fault(status, body), BodyError::NoEnvelope, "{status} {body}");
        }
    }

    #[test]
    fn an_error_is_read_from_the_envelope_and_not_from_the_status() {
        let body = r#"{"success": false, "error": {"__type": "Not Found Error"}}"#;
        for status in [200, 404, 500] {
            let error = answer(status, body).unwrap_err();
            assert_eq!(error.action_error().unwrap().kind, ActionErrorKind::NotFound, "{status}");
            assert_eq!(error.response().status(), status);
            assert_eq!(error.response().body(), body);
        }
    }

    #[test]
    fn a_result_of_another_shape_is_an_error_of_its_own() {
        let error = answer(200, r#"{"success": true, "result": {"site_title": 7}}"#).unwrap_err();
        assert!(matches!(error, ResponseError::Result { .. }));
    }

    #[test]
    fn a_redirect_is_an_error_that_names_the_address() {
        let redirect = |location: &str| {
            let response = Response::builder().status(302).header("location", location).body(Bytes::new()).unwrap();
            decode(&StatusShow::builder().build(), response).map(|_| ()).unwrap_err().to_string()
        };
        assert_eq!(
            redirect("https://login.example.org/"),
            "the site redirects the call to https://login.example.org/"
        );
        assert_eq!(redirect("/user/login"), "the site redirects the call");
    }

    #[test]
    fn the_debug_form_of_an_error_has_the_size_of_the_body_and_not_the_body() {
        let error = answer(502, "<html>secret</html>").unwrap_err();
        assert!(format!("{error:?}").contains("502 Bad Gateway with 19 bytes"), "{error:?}");
        assert!(!format!("{error:?}").contains("secret"));
    }
}
