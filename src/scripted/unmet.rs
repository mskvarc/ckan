//! What didn't go the way a script says.

use crate::scripted::Calls;
use http::{Method, Uri};
use std::fmt::Display;

/// What didn't go the way a script says, from [`Script::verify`](crate::scripted::Script::verify).
///
/// Its text has a line for each expectation and each request.
///
/// The struct is `#[non_exhaustive]` because a script may be able to find out more later.
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("the site was not used as scripted{}{}", lines(expectations), lines(requests))]
#[non_exhaustive]
pub struct Unmet {
    /// The expectations that weren't called as often as they ask, in the script's order.
    pub expectations: Vec<UnmetExpectation>,
    /// The requests that met no expectation, in the order they came in.
    pub requests: Vec<UnmatchedRequest>,
}

/// An expectation that wasn't called as often as it asks.
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display)]
#[display("expectation {index}, {method} {uri}, is called {calls}, and was called {taken} times")]
#[non_exhaustive]
pub struct UnmetExpectation {
    /// Its position in the script, counting from 0.
    pub index: usize,
    /// The method of its request.
    pub method: Method,
    /// The address of its request.
    pub uri: Uri,
    /// How often it asks to be called.
    pub calls: Calls,
    /// How often it was called.
    pub taken: u64,
}

/// A request that met no expectation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display)]
#[display("{method} {uri} met no expectation")]
#[non_exhaustive]
pub struct UnmatchedRequest {
    /// Its method.
    pub method: Method,
    /// Its address.
    pub uri: Uri,
}

/// Puts each item on a line of its own.
fn lines(items: &[impl Display]) -> String {
    let lines: Vec<String> = items.iter().map(|item| format!("\n  {item}")).collect();
    lines.concat()
}
