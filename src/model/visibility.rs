//! Who may see a dataset.

use serde::{Deserialize, Serialize};

/// Who may see a dataset. CKAN writes it as a yes or no that says whether the dataset is private.
///
/// The enum is exhaustive: a dataset is one or the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Visibility {
    /// Everyone.
    #[default]
    Public,
    /// The members of the dataset's organization, the dataset's collaborators and the sysadmins.
    Private,
}

// No derive can convert from a yes or no.
impl From<bool> for Visibility {
    fn from(is_private: bool) -> Visibility {
        if is_private { Visibility::Private } else { Visibility::Public }
    }
}

// No derive can convert this to a yes or no.
impl From<Visibility> for bool {
    fn from(visibility: Visibility) -> bool {
        match visibility {
            Visibility::Public => false,
            Visibility::Private => true,
        }
    }
}
