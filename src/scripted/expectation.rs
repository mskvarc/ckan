//! A call that a script expects, and what it answers.

use crate::{
    http::{ApiEndpoint, RequestError, ResponseError, decode, download::Download, operation::Operation},
    model::ShapeError,
    scripted::{Answer, Calls, ScriptError, Strictness, call::Call, rule::Rule},
};
use bytes::Bytes;
use http::{Request, Response};

/// Builds a call's request for a site.
type Writer<'o> = Box<dyn Fn(&ApiEndpoint) -> Result<Request<Bytes>, RequestError> + 'o>;
/// Reads a response the way the client will.
type Reader<'o> = Box<dyn Fn(Response<Bytes>) -> Result<(), ShapeError> + 'o>;

/// A call that a script expects, and what it answers.
///
/// Start with [`of`](Self::of) or [`of_download`](Self::of_download), and give it a first answer. If you add more,
/// they're given one after the other, and then the last one again and again.
///
/// ```
/// use ckan::{
///     http::{ActionErrorKind, operation::PackageDelete},
///     scripted::{Answer, Calls, Expectation, Strictness},
/// };
///
/// let delete = PackageDelete::builder("air-quality-2025").build();
/// let expectation = Expectation::of(&delete)
///     .answer(Answer::done())
///     .then(Answer::error(ActionErrorKind::NotFound, "Not found"))
///     .calls(Calls::Exactly(2))
///     .strictness(Strictness::Exact);
/// # let _ = expectation;
/// ```
#[derive(derive_more::Debug)]
pub struct Expectation<'o> {
    /// Builds the call's request.
    #[debug(skip)]
    writer: Writer<'o>,
    /// Reads an answer to the call.
    #[debug(skip)]
    reader: Reader<'o>,
    /// The answer to the first call.
    first: Answer,
    /// The answers to the calls after that.
    then: Vec<Answer>,
    /// How many calls it answers.
    calls: Calls,
    /// How closely a request has to follow the call.
    strictness: Strictness,
}

/// An [`Expectation`] that still needs its first answer.
#[derive(derive_more::Debug)]
#[must_use = "an expectation needs an answer"]
pub struct ExpectationBuilder<'o> {
    /// Builds the call's request.
    #[debug(skip)]
    writer: Writer<'o>,
    /// Reads an answer to the call.
    #[debug(skip)]
    reader: Reader<'o>,
}

impl<'o> Expectation<'o> {
    /// Expects `operation`, from the crate or your own.
    pub fn of<O: Operation>(operation: &'o O) -> ExpectationBuilder<'o> {
        ExpectationBuilder {
            writer: Box::new(|site| site.request(operation)),
            reader: Box::new(|response| match decode(operation, response) {
                Err(ResponseError::Result { source, .. }) => Err(source),
                // Any other error is what the script wants the client to get.
                Ok(_) | Err(_) => Ok(()),
            }),
        }
    }

    /// Expects `download`, from the crate or your own.
    pub fn of_download<D: Download>(download: &'o D) -> ExpectationBuilder<'o> {
        ExpectationBuilder {
            writer: Box::new(|site| site.download_request(download)),
            reader: Box::new(|_| Ok(())),
        }
    }

    /// Gives `answer` to the next call that doesn't have one yet.
    #[must_use]
    pub fn then(mut self, answer: Answer) -> Expectation<'o> {
        self.then.push(answer);
        self
    }

    /// Sets how often the call is made: [`Calls::AtLeastOnce`] by default.
    #[must_use]
    pub const fn calls(mut self, calls: Calls) -> Expectation<'o> {
        self.calls = calls;
        self
    }

    /// Sets how closely a request has to follow the call: [`Strictness::Partial`] by default.
    #[must_use]
    pub const fn strictness(mut self, strictness: Strictness) -> Expectation<'o> {
        self.strictness = strictness;
        self
    }

    /// Writes the request and the answers for `site`. `index` is the expectation's position in its script.
    pub(super) fn written_for(self, site: &ApiEndpoint, index: usize) -> Result<Rule, ScriptError> {
        let request = (self.writer)(site).map_err(|source| ScriptError::Request { index, source })?;
        let written = |answer: Answer| {
            let response = answer.written_for(request.uri());
            // Cloned because reading takes a response apart.
            (self.reader)(response.clone()).map_err(|source| ScriptError::Result { index, source })?;
            Ok(response)
        };
        Ok(Rule {
            expected: Call::of(&request),
            first: written(self.first)?,
            then: self.then.into_iter().map(written).collect::<Result<_, ScriptError>>()?,
            calls: self.calls,
            strictness: self.strictness,
            // Cloned because the request is only borrowed here.
            method: request.method().clone(),
            uri: request.uri().clone(),
        })
    }
}

impl<'o> ExpectationBuilder<'o> {
    /// Gives `answer` to the first call.
    #[must_use]
    pub fn answer(self, answer: Answer) -> Expectation<'o> {
        Expectation {
            writer: self.writer,
            reader: self.reader,
            first: answer,
            then: Vec::new(),
            calls: Calls::default(),
            strictness: Strictness::default(),
        }
    }
}
