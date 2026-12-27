//! Tags.

use crate::model::{Dataset, OtherFields, RecordId, RefusedName, State, TagName, Unchecked};
use serde::{Deserialize, Serialize};

/// A tag as a site returns it.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Tag {
    /// The id.
    pub id: RecordId,
    /// The name, which is also the tag's text.
    pub name: TagName,
    /// The text to show, which a plugin can translate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// The vocabulary the tag belongs to, or `None` for a free tag.
    pub vocabulary_id: Option<RecordId>,
    /// The state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
    /// The public datasets that have the tag, as they are in the search index. They're here only if you asked
    /// `tag_show` for them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packages: Option<Vec<Dataset>>,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// The tags a search found.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FoundTags {
    /// How many tags the search found, across all pages.
    pub count: u64,
    /// The tags on this page.
    pub results: Vec<Tag>,
}

/// A tag of a dataset as you send it.
///
/// A plain text is the name of a free tag, and CKAN creates the tag if it doesn't exist.
///
/// ```
/// use ckan::model::TagDraft;
///
/// let tag = TagDraft::from("alpine").of_vocabulary("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4");
/// assert_eq!(
///     serde_json::to_string(&tag)?,
///     r#"{"name":"alpine","vocabulary_id":"1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4"}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct TagDraft {
    /// The name.
    name: Unchecked<TagName>,
    /// The vocabulary the tag belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    vocabulary_id: Option<RecordId>,
}

impl TagDraft {
    /// Makes this the tag of the same name in a vocabulary. CKAN finds the vocabulary by its id, not by its name.
    #[must_use]
    pub fn of_vocabulary(self, id: impl Into<RecordId>) -> TagDraft {
        TagDraft {
            name: self.name,
            vocabulary_id: Some(id.into()),
        }
    }

    /// The name, if CKAN would refuse it.
    pub(crate) fn refused(&self) -> Option<&RefusedName> {
        self.name.refused()
    }
}

// There's no derive for this: a name on its own makes a free tag.
impl<N: Into<Unchecked<TagName>>> From<N> for TagDraft {
    fn from(name: N) -> TagDraft {
        TagDraft {
            name: name.into(),
            vocabulary_id: None,
        }
    }
}

// No derive can leave out what only the site writes.
impl From<Tag> for TagDraft {
    fn from(tag: Tag) -> TagDraft {
        TagDraft {
            name: tag.name.into(),
            vocabulary_id: tag.vocabulary_id,
        }
    }
}
