//! An operation whose file is sent piece by piece.

use crate::{
    http::{
        SiteProfile,
        operation::{ActionName, Arguments, ArgumentsError, Operation, Requirement},
    },
    model::{RawJson, ShapeError},
};

/// An operation whose file isn't one of its arguments but is sent along with them, piece by piece. So the operation
/// itself doesn't know that the call needs what the file needs.
#[derive(Debug)]
pub(crate) struct Streamed<'o, O> {
    /// The operation.
    operation: &'o O,
    /// What the file needs from the site.
    needed: Option<Requirement>,
}

impl<'o, O> Streamed<'o, O> {
    /// The operation with a file that needs `needed` from the site.
    pub(crate) const fn new(operation: &'o O, needed: Option<Requirement>) -> Streamed<'o, O> {
        Streamed { operation, needed }
    }
}

impl<O: Operation> Operation for Streamed<'_, O> {
    type Output = O::Output;

    fn action(&self) -> ActionName {
        self.operation.action()
    }

    fn arguments(&self, site: &SiteProfile) -> Result<Arguments, ArgumentsError> {
        self.operation.arguments(site)
    }

    fn requirement(&self) -> Requirement {
        // Cloned because a requirement is made for each call, and the file keeps its own.
        self.operation.requirement().and(self.needed.clone())
    }

    fn read(&self, result: RawJson) -> Result<O::Output, ShapeError> {
        self.operation.read(result)
    }
}
