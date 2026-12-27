//! Why JSON couldn't be read into a type.

use crate::model::json_reader::UnreadableError;

/// The JSON doesn't have the shape of the type it's read into.
///
/// The message says what's missing or has the wrong type, and where. An answer can hold a token, so the message names the
/// kind of value that's in the wrong place and doesn't show the value.
#[derive(Debug, Clone, thiserror::Error)]
#[error(transparent)]
pub struct ShapeError(#[from] UnreadableError);
