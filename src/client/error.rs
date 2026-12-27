//! Why a call failed.

use crate::http::{ActionError, ActionErrorKind, RequestError, ResponseError, Unsupported};

/// Why a call failed. `E` is the transport's error.
///
/// ```
/// use ckan::{client::ClientError, http::ActionErrorKind};
///
/// fn advice<E>(error: &ClientError<E>) -> &'static str {
///     match error {
///         ClientError::Unsupported(_) => "nothing was sent: this portal cannot do it",
///         ClientError::Transport(_) => "the portal did not answer, try again later",
///         _ => match error.kind() {
///             Some(ActionErrorKind::NotFound) => "check the name",
///             Some(ActionErrorKind::Authorization) => "check the token",
///             _ => "the portal answered with an error",
///         },
///     }
/// }
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ClientError<E> {
    /// The operation couldn't be turned into a request. Nothing was sent.
    ///
    /// It never holds [`RequestError::Unsupported`], which has its own variant here.
    #[error("the call could not be turned into a request")]
    Request(#[source] RequestError),
    /// The site lacks something the call needs, or may lack it and would then misread the call. Nothing was sent.
    #[error("the site does not support the call")]
    Unsupported(#[source] Unsupported),
    /// The site answered with an error, or with something that isn't an answer from CKAN.
    #[error("the call was not answered with a result")]
    Response(#[source] ResponseError),
    /// No response was received.
    #[error("the transport failed")]
    Transport(#[source] E),
}

impl<E> ClientError<E> {
    /// The error the action answered with, if it did.
    #[must_use]
    pub fn action_error(&self) -> Option<&ActionError> {
        match self {
            Self::Response(error) => error.action_error(),
            Self::Request(_) | Self::Unsupported(_) | Self::Transport(_) => None,
        }
    }

    /// The kind of error the action answered with, if it did.
    #[must_use]
    pub fn kind(&self) -> Option<&ActionErrorKind> {
        self.action_error().map(|error| &error.kind)
    }
}

// There's no derive for this: a call the site doesn't support becomes an error of its own.
impl<E> From<RequestError> for ClientError<E> {
    fn from(error: RequestError) -> ClientError<E> {
        match error {
            RequestError::Unsupported(unsupported) => ClientError::Unsupported(unsupported),
            other @ (RequestError::Arguments(_)
            | RequestError::ActionName { .. }
            | RequestError::PathPart { .. }
            | RequestError::Uri(_)
            | RequestError::Header { .. }) => ClientError::Request(other),
        }
    }
}
