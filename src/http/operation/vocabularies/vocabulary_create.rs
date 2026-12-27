//! `vocabulary_create`: a new vocabulary.

use crate::{
    http::operation::vocabularies::VocabularyTags,
    model::{List, TagName, Unchecked, Vocabulary, VocabularyName},
};

operation! {
    /// Creates a vocabulary with its first tags.
    ///
    /// Calls the `vocabulary_create` action, which only a sysadmin may use.
    ///
    /// ```
    /// use ckan::http::operation::VocabularyCreate;
    ///
    /// let create = VocabularyCreate::builder("genres").tags(["jazz", "soul"]).build();
    /// # let _ = create;
    /// ```
    VocabularyCreate, VocabularyCreateBuilder: "vocabulary_create" -> Vocabulary;
    start {
        /// The name, which no other vocabulary may have.
        name: Unchecked<VocabularyName>,
    }
    optional {
        /// The names of the tags. Without them, the vocabulary starts out empty. If a name is there twice, CKAN fails
        /// with an `Internal` error and creates nothing.
        #[builder(with = |tags: impl Into<List<Unchecked<TagName>>>| VocabularyTags(tags.into()))]
        tags: VocabularyTags,
    }
}
