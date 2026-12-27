//! A site that answers the way you tell it to.

use crate::{
    http::ApiEndpoint,
    scripted::{Expectation, ScriptError, UnmatchedRequest, Unmet, answer::unexpected, call::Call, rule::Rule},
};
use bon::bon;
use bytes::Bytes;
use http::{Request, Response};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A site that answers the way you tell it to, and keeps what it was asked.
///
/// A request gets the answer of the first expectation that it matches and that still has a call left. If it matches
/// none, the script refuses it with status 400, as CKAN does with an action it doesn't have, and
/// [`verify`](Self::verify) reports it.
///
/// Only a request's path is compared with the site's address, so the host can be a different one. What's known about
/// the site decides how the expected calls are written, as it does for a client: if the site doesn't support a call,
/// you get an error when you build the script.
///
/// A script is a [`Transport`](crate::client::Transport) and a
/// [`StreamingTransport`](crate::client::StreamingTransport), and you share it by reference or in an `Arc`. See the
/// [module](crate::scripted) for an example.
#[derive(Debug)]
pub struct Script {
    /// The site.
    endpoint: ApiEndpoint,
    /// The expectations, in order.
    rules: Vec<Rule>,
    /// What has come in so far.
    journal: Mutex<Journal>,
}

/// What has come in to a script so far.
#[derive(Debug)]
struct Journal {
    /// How many calls each expectation has answered.
    taken: Vec<u64>,
    /// Every request, in order.
    requests: Vec<Request<Bytes>>,
    /// The requests that met no expectation.
    unmatched: Vec<UnmatchedRequest>,
}

#[bon]
impl Script {
    /// Builds a script that answers as the site `endpoint`. `expectation` adds an expectation after the ones already
    /// there.
    ///
    /// # Errors
    ///
    /// Returns [`ScriptError`] for the first expectation whose call the site doesn't support, or whose answer has a
    /// result the operation can't read.
    #[builder]
    pub fn new(#[builder(field)] expectations: Vec<Expectation<'_>>, endpoint: ApiEndpoint) -> Result<Script, ScriptError> {
        let expectations = expectations.into_iter().enumerate();
        let rules: Vec<Rule> = expectations
            .map(|(index, expectation)| expectation.written_for(&endpoint, index))
            .collect::<Result<_, _>>()?;
        Ok(Script {
            endpoint,
            journal: Mutex::new(Journal {
                taken: vec![0; rules.len()],
                requests: Vec::new(),
                unmatched: Vec::new(),
            }),
            rules,
        })
    }
}

impl<'o, S: script_builder::State> ScriptBuilder<'o, S> {
    /// Adds an expectation after the ones already there.
    pub fn expectation(mut self, expectation: Expectation<'o>) -> ScriptBuilder<'o, S> {
        self.expectations.push(expectation);
        self
    }
}

impl Script {
    /// The site the script answers as.
    #[must_use]
    pub const fn endpoint(&self) -> &ApiEndpoint {
        &self.endpoint
    }

    /// Answers a request and keeps it.
    pub fn respond(&self, request: Request<Bytes>) -> Response<Bytes> {
        let received = Call::of(&request);
        let mut journal = self.journal();
        let mut rules = self.rules.iter().zip(&mut journal.taken);
        let answer = rules.find_map(|(rule, taken)| {
            let answer = rule.answer(&received, *taken)?;
            *taken += 1;
            Some(answer)
        });
        if answer.is_none() {
            journal.unmatched.push(UnmatchedRequest {
                // Cloned because the request itself is kept whole.
                method: request.method().clone(),
                uri: request.uri().clone(),
            });
        }
        journal.requests.push(request);
        answer.unwrap_or_else(unexpected)
    }

    /// Returns every request that came in, as it was sent and in order, whether or not it met an expectation.
    #[must_use]
    pub fn received(&self) -> Vec<Request<Bytes>> {
        // Cloned because the script keeps receiving. A clone shares the body.
        self.journal().requests.clone()
    }

    /// Checks that every expectation was called as often as it asks, and that every request met one.
    ///
    /// # Errors
    ///
    /// Returns [`Unmet`] when that's not so, with everything that went differently.
    pub fn verify(&self) -> Result<(), Unmet> {
        let journal = self.journal();
        let rules = self.rules.iter().zip(&journal.taken).enumerate();
        let unmet = Unmet {
            expectations: rules.filter_map(|(index, (rule, &taken))| rule.unmet(index, taken)).collect(),
            // Cloned because the report outlives the script.
            requests: journal.unmatched.clone(),
        };
        if unmet.expectations.is_empty() && unmet.requests.is_empty() {
            Ok(())
        } else {
            Err(unmet)
        }
    }

    /// What has come in so far. A thread that panicked while it held the journal still left it whole, because nothing
    /// in between can panic.
    fn journal(&self) -> MutexGuard<'_, Journal> {
        self.journal.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
