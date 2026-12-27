//! An extra field of a record.

use crate::model::{OtherFields, null::null_as_default};
use serde::{Deserialize, Serialize};

/// An extra field of a dataset, a group or an organization, which a site takes without having to define it.
///
/// ```
/// use ckan::model::Extra;
///
/// let extra = Extra::from(("frequency", "monthly"));
/// assert_eq!(
///     (extra.key.as_str(), extra.value.as_str()),
///     ("frequency", "monthly")
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Extra {
    /// The key. A record has each key once.
    pub key: String,
    /// The value.
    #[serde(default, deserialize_with = "null_as_default")]
    pub value: String,
    /// Anything else a site returns with it. Before CKAN 2.12, a group's extras have an id and a state.
    #[serde(flatten)]
    pub other: OtherFields,
}

// No derive can make a key and a value from a pair.
impl<K: Into<String>, V: Into<String>> From<(K, V)> for Extra {
    fn from((key, value): (K, V)) -> Extra {
        Extra {
            key: key.into(),
            value: value.into(),
            other: OtherFields::default(),
        }
    }
}
