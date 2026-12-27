//! An expectation as a script keeps it.

use crate::scripted::{Calls, Strictness, UnmetExpectation, call::Call};
use bytes::Bytes;
use http::{Method, Response, Uri};

/// An expectation as a script keeps it: the request it's for, and the responses it gives.
#[derive(Debug)]
pub(super) struct Rule {
    /// The method of the request.
    pub(super) method: Method,
    /// The address of the request.
    pub(super) uri: Uri,
    /// The request in the form it's compared in.
    pub(super) expected: Call,
    /// The response to the first call.
    pub(super) first: Response<Bytes>,
    /// The responses to the calls after that. The last one is given again and again.
    pub(super) then: Vec<Response<Bytes>>,
    /// How many calls it answers.
    pub(super) calls: Calls,
    /// How closely a request has to follow it.
    pub(super) strictness: Strictness,
}

impl Rule {
    /// Returns the response to `received` after `taken` earlier calls, or `None` when the rule isn't for it or has no
    /// calls left.
    pub(super) fn answer(&self, received: &Call, taken: u64) -> Option<Response<Bytes>> {
        if !self.calls.has_one_after(taken) || !self.expected.is_followed_by(received, self.strictness) {
            return None;
        }
        let later = usize::try_from(taken).ok().and_then(|taken| taken.checked_sub(1));
        let response = later.map_or(&self.first, |later| self.then.get(later).or_else(|| self.then.last()).unwrap_or(&self.first));
        // Cloned because the rule keeps its responses for the next call. A clone shares the body.
        Some(response.clone())
    }

    /// Reports the rule at `index` if `taken` calls aren't what it asks for.
    pub(super) fn unmet(&self, index: usize, taken: u64) -> Option<UnmetExpectation> {
        (!self.calls.is_met_by(taken)).then(|| UnmetExpectation {
            index,
            // Cloned because the report outlives the script.
            method: self.method.clone(),
            uri: self.uri.clone(),
            calls: self.calls,
            taken,
        })
    }
}
