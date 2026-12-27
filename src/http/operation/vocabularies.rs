//! Operations on vocabularies.

use crate::model::{List, TagName, Unchecked};
use serde::{Serialize, Serializer};

pub(super) mod vocabulary_create;
pub(super) mod vocabulary_delete;
pub(super) mod vocabulary_list;
pub(super) mod vocabulary_show;
pub(super) mod vocabulary_update;

/// A vocabulary's tags, the way a client writes them. CKAN takes an object for each tag and ignores the vocabulary in
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct VocabularyTags(List<Unchecked<TagName>>);

/// One tag of a vocabulary, the way a client writes it.
#[derive(Serialize)]
struct VocabularyTag<'a> {
    /// The name.
    name: &'a Unchecked<TagName>,
}

// No derive can write an object for each name.
impl Serialize for VocabularyTags {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.as_slice().iter().map(|name| VocabularyTag { name }))
    }
}
