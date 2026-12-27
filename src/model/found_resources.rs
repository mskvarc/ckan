//! What a search for resources asks for and finds.

use crate::model::{Resource, ResourceField};
use serde::{Deserialize, Serialize};

/// A condition on one field of a resource: the text is somewhere in it, ignoring case.
///
/// ```
/// use ckan::model::ResourceTerm;
///
/// let term = ResourceTerm::from(("format", "csv"));
/// assert_eq!(serde_json::to_string(&term)?, r#""format:csv""#);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display, Serialize)]
#[display("{field}:{text}")]
#[serde(into = "String")]
pub struct ResourceTerm {
    /// The field.
    field: ResourceField,
    /// The text.
    text: String,
}

// No derive can make a condition from a pair.
impl<F: Into<ResourceField>, T: Into<String>> From<(F, T)> for ResourceTerm {
    fn from((field, text): (F, T)) -> ResourceTerm {
        ResourceTerm {
            field: field.into(),
            text: text.into(),
        }
    }
}

// No derive can write a field and a text as one.
impl From<ResourceTerm> for String {
    fn from(term: ResourceTerm) -> String {
        term.to_string()
    }
}

/// The resources a search found.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[non_exhaustive]
pub struct FoundResources {
    /// How many resources the search found across all pages.
    pub count: u64,
    /// The resources on this page.
    pub results: Vec<Resource>,
}
