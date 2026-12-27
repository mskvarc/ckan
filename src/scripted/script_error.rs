//! Why a script can't be built.

use crate::{http::RequestError, model::ShapeError};

/// Why a script can't be built. Each variant says which expectation is wrong, counting from 0.
///
/// The enum is `#[non_exhaustive]` because a new kind of answer can be wrong in a new way.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ScriptError {
    /// The call can't be sent to the script's site, for example because it needs a later release than the site's
    /// profile says.
    #[error("the call of expectation {index} cannot be sent to the site of the script")]
    Request {
        /// The position of the expectation.
        index: usize,
        /// Why.
        #[source]
        source: RequestError,
    },
    /// An answer has a result the operation can't read, so the client would fail on it.
    #[error("expectation {index} has a result that its operation cannot read")]
    Result {
        /// The position of the expectation.
        index: usize,
        /// What's missing or has the wrong type.
        #[source]
        source: ShapeError,
    },
}
