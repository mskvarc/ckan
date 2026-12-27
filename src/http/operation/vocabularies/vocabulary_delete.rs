//! `vocabulary_delete`: deleting a vocabulary.

use crate::model::VocabularyRef;

operation! {
    /// Deletes a vocabulary that has no tags.
    ///
    /// Calls the `vocabulary_delete` action, which only a sysadmin may use. As long as the vocabulary has a tag, CKAN
    /// fails with an `Internal` error that doesn't say why, and deletes nothing. You can delete the tags with
    /// `tag_delete`.
    ///
    /// ```
    /// use ckan::http::operation::VocabularyDelete;
    ///
    /// let delete = VocabularyDelete::builder("genres").build();
    /// # let _ = delete;
    /// ```
    VocabularyDelete, VocabularyDeleteBuilder: "vocabulary_delete" -> ();
    start {
        /// The vocabulary.
        id: VocabularyRef,
    }
}
