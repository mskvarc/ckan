//! What a client writes for a field that can be cleared.

use serde::{Serialize, Serializer};

/// What a client writes for one field: a new value, or that the current one is cleared.
///
/// The setter of such a field takes either one, in a draft as well as in a patch, and a plain value counts as a new
/// one. A draft seldom needs to clear anything. The exception is a draft for an update, because an update keeps most of
/// the values its draft leaves out.
///
/// ```
/// use ckan::model::{Change, DatasetChanges};
///
/// let changes = DatasetChanges::builder()
///     .title("Air quality 2025")
///     .notes(Change::Clear)
///     .build()?;
/// assert_eq!(
///     serde_json::to_string(&changes)?,
///     r#"{"title":"Air quality 2025","notes":""}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// A draft clears a value the same way:
///
/// ```
/// use ckan::model::{Change, GroupDraft};
///
/// // `group_update` keeps a group's description if the draft has none.
/// let draft = GroupDraft::builder()
///     .name("water")
///     .description(Change::Clear)
///     .build()?;
/// assert_eq!(
///     serde_json::to_string(&draft)?,
///     r#"{"name":"water","description":"","groups":[],"extras":[]}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The enum is exhaustive: there's nothing else you can do with a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Change<T> {
    /// The field gets this value.
    Set(T),
    /// The field loses its value. Afterwards a text is empty, and a number or a time is `None`.
    Clear,
}

impl<T> From<T> for Change<T> {
    fn from(value: T) -> Change<T> {
        Change::Set(value)
    }
}

// There's no derive for this: the conversion copies the text.
impl From<&String> for Change<String> {
    fn from(text: &String) -> Change<String> {
        Change::from(text.as_str())
    }
}

// There's no derive for this: the conversion copies the text.
impl From<&str> for Change<String> {
    fn from(text: &str) -> Change<String> {
        Change::Set(text.to_owned())
    }
}

// No derive can write a variant without data as an empty text, which is how you tell CKAN to remove a value of any
// kind. CKAN reads `null` as a field that isn't there, and `resource_patch` then keeps the name, the size and others.
impl<T: Serialize> Serialize for Change<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Set(value) => value.serialize(serializer),
            Self::Clear => serializer.serialize_str(""),
        }
    }
}
