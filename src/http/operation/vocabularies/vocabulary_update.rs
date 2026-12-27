//! `vocabulary_update`: changing a vocabulary's name or tags.

use crate::{
    http::operation::vocabularies::VocabularyTags,
    model::{List, TagName, Unchecked, Vocabulary, VocabularyName, VocabularyRef},
};

operation! {
    /// Changes a vocabulary's name or tags. Whatever you don't set stays as it is.
    ///
    /// Calls the `vocabulary_update` action, which only a sysadmin may use.
    ///
    /// The new list replaces the vocabulary's tags: a tag that isn't in it is **deleted**, and the datasets that have
    /// it lose it. On CKAN 2.12.2 they keep showing it, because the search index isn't updated, and the next
    /// `package_patch` that changes such a dataset puts the tag back into the vocabulary. `tag_delete` removes a tag on
    /// every release, so delete tags with that, and use this call to add some.
    ///
    /// ```
    /// use ckan::http::operation::VocabularyUpdate;
    ///
    /// let update = VocabularyUpdate::builder("genres").tags(["jazz", "soul", "funk"]).build();
    /// # let _ = update;
    /// ```
    VocabularyUpdate, VocabularyUpdateBuilder: "vocabulary_update" -> Vocabulary;
    start {
        /// The vocabulary.
        id: VocabularyRef,
    }
    optional {
        /// The new name, which no other vocabulary may have.
        #[builder(into)]
        name: Unchecked<VocabularyName>,
        /// The names of all the tags the vocabulary has from now on. An empty list deletes every tag. If a new name is
        /// there twice, CKAN fails with an `Internal` error and changes nothing.
        #[builder(with = |tags: impl Into<List<Unchecked<TagName>>>| VocabularyTags(tags.into()))]
        tags: VocabularyTags,
    }
}
