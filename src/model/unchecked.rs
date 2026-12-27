//! A name as you give it, checked when the document it's in is built.

use crate::model::{NameError, RefusedName};
use serde::{Serialize, Serializer, ser::Error};
use std::str::FromStr;

/// A name as you give it: either a name, or a text that may not be one.
///
/// Builders take one of these, so you can write a name as plain text, and `build()` reports every text that isn't a
/// name in one go.
///
/// ```
/// use ckan::model::DatasetDraft;
///
/// let refused = DatasetDraft::builder()
///     .name("Air quality")
///     .tags(["air", "a,b"])
///     .build()
///     .unwrap_err();
/// assert_eq!(refused.names().len(), 2);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Unchecked<N>(Result<N, RefusedName>);

impl<N> Unchecked<N> {
    /// Wraps a name that needs no check.
    pub(crate) const fn known(name: N) -> Unchecked<N> {
        Unchecked(Ok(name))
    }

    /// The text, if it isn't a name.
    pub(crate) fn refused(&self) -> Option<&RefusedName> {
        self.0.as_ref().err()
    }
}

// No derive can parse the text as a name.
impl<N: FromStr<Err = NameError>> From<&str> for Unchecked<N> {
    fn from(text: &str) -> Unchecked<N> {
        Unchecked(text.parse().map_err(|source| RefusedName { text: text.to_owned(), source }))
    }
}

// No derive can parse the text as a name.
impl<N: FromStr<Err = NameError>> From<&String> for Unchecked<N> {
    fn from(text: &String) -> Unchecked<N> {
        Unchecked::from(text.as_str())
    }
}

// No derive can parse the text as a name.
impl<N: FromStr<Err = NameError>> From<String> for Unchecked<N> {
    fn from(text: String) -> Unchecked<N> {
        Unchecked::from(text.as_str())
    }
}

// No derive can refuse to write one of the variants.
impl<N: Serialize> Serialize for Unchecked<N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match &self.0 {
            Ok(name) => name.serialize(serializer),
            Err(refused) => Err(S::Error::custom(format_args!("{refused}: {}", refused.source))),
        }
    }
}
