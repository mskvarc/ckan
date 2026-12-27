//! The part of a call that needs something a site may lack.

use crate::http::operation::ArgumentName;

/// The part of a call that needs something from the site: the action, or one argument as you gave it.
///
/// The enum is exhaustive: a call has no other parts.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, derive_more::Display)]
pub enum CallPart {
    /// The action itself.
    #[default]
    #[display("the action")]
    Action,
    /// An argument, or the value you gave it.
    #[display("the argument `{_0}`")]
    Argument(ArgumentName),
}
