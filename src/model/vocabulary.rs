//! Vocabularies of tags.

use crate::model::{OtherFields, RecordId, Tag, VocabularyName};
use serde::{Deserialize, Serialize};

/// A vocabulary as a site returns it: a closed list of tags that only a sysadmin can change.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Vocabulary {
    /// The id.
    pub id: RecordId,
    /// The name.
    pub name: VocabularyName,
    /// The tags, in no particular order.
    pub tags: Vec<Tag>,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}
