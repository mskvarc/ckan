//! Several values of one kind, as you pass them in.

use serde::Serialize;

/// Several values of one kind, made from anything iterable whose items convert to it.
///
/// Setters for several values take one of these, so an array of plain texts is enough.
///
/// ```
/// use ckan::model::{List, RecordId};
///
/// let ids: List<RecordId> = ["a", "b"].into();
/// assert_eq!(ids.as_slice(), [RecordId::from("a"), RecordId::from("b")]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct List<T>(Vec<T>);

impl<T> List<T> {
    /// The values, in the order you gave them.
    #[must_use]
    pub const fn as_slice(&self) -> &[T] {
        self.0.as_slice()
    }
}

// A derive would also demand a default for the items.
impl<T> Default for List<T> {
    fn default() -> List<T> {
        List(Vec::new())
    }
}

// No derive can convert the items as well.
impl<T, I: IntoIterator<Item: Into<T>>> From<I> for List<T> {
    fn from(values: I) -> List<T> {
        List(values.into_iter().map(Into::into).collect())
    }
}
