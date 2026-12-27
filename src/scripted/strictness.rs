//! How closely a request follows an expectation.

/// How closely a request has to follow an expectation's call.
///
/// Either way, everything below the host in the address of the action or the file has to be the same. An object's
/// members are compared in any order, and numbers as they're written, so `1` isn't `1.0`. Headers aren't compared, but
/// you'll find them in [`Script::received`](crate::scripted::Script::received).
///
/// The enum is exhaustive: a request matches in part or as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Strictness {
    /// The request has every argument and every file of the call, each with the same value, and may have more.
    #[default]
    Partial,
    /// The request has the call's arguments and files, and no others.
    Exact,
}
