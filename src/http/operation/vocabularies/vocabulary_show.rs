//! `vocabulary_show`: one vocabulary.

use crate::model::{Vocabulary, VocabularyRef};

operation! {
    /// Shows a vocabulary with all of its tags.
    ///
    /// Calls the `vocabulary_show` action, which is open to everyone.
    ///
    /// ```
    /// use ckan::http::operation::VocabularyShow;
    ///
    /// let show = VocabularyShow::builder("genres").build();
    /// # let _ = show;
    /// ```
    VocabularyShow, VocabularyShowBuilder: "vocabulary_show" -> Vocabulary;
    start {
        /// The vocabulary.
        id: VocabularyRef,
    }
}
