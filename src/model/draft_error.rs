//! Why a draft can't be sent.

use crate::model::NameError;
use std::fmt::{self, Display, Formatter};

/// A draft has texts that CKAN doesn't accept as the names they stand for.
///
/// It holds every such text, so you can correct them all at once.
///
/// ```
/// use ckan::model::DatasetDraft;
///
/// let refused = DatasetDraft::builder().name("Air").build().unwrap_err();
/// assert_eq!(
///     refused.to_string(),
///     "`Air` cannot be a name: it has the character 'A'"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}", Listed(names))]
pub struct DraftError {
    /// The texts. There's always at least one.
    names: Vec<RefusedName>,
}

/// A text that isn't a name, and why.
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("`{text}` cannot be a name")]
pub struct RefusedName {
    /// The text.
    pub text: String,
    /// Why it isn't a name.
    pub source: NameError,
}

impl DraftError {
    /// Returns the texts that aren't names, in the order of the fields.
    #[must_use]
    pub const fn names(&self) -> &[RefusedName] {
        self.names.as_slice()
    }

    /// Fails if a name in a draft was refused.
    pub(crate) fn unless_none<'n>(refused: impl Iterator<Item = &'n RefusedName>) -> Result<(), DraftError> {
        // Cloned because the error outlives the draft.
        let names: Vec<RefusedName> = refused.cloned().collect();
        if names.is_empty() { Ok(()) } else { Err(DraftError { names }) }
    }
}

/// The refused texts on one line, each with its reason and separated by `; `.
struct Listed<'a>(&'a [RefusedName]);

// No derive can join a list.
impl Display for Listed<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.iter().enumerate().try_for_each(|(index, name)| {
            let separator = if index == 0 { "" } else { "; " };
            write!(formatter, "{separator}{name}: {}", name.source)
        })
    }
}
