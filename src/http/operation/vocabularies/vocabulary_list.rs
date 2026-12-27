//! `vocabulary_list`: the vocabularies.

use crate::model::Vocabulary;

operation! {
    /// Lists a site's vocabularies with all of their tags, in no particular order.
    ///
    /// Calls the `vocabulary_list` action, which is open to everyone.
    ///
    /// ```
    /// use ckan::http::operation::VocabularyList;
    ///
    /// let list = VocabularyList::builder().build();
    /// # let _ = list;
    /// ```
    VocabularyList, VocabularyListBuilder: "vocabulary_list" -> Vec<Vocabulary>;
}
