//! `tag_show`: one tag.

use crate::model::{Tag, TagRef, VocabularyRef};

operation! {
    /// Shows a tag, and its datasets if you ask for them.
    ///
    /// Calls the `tag_show` action, which is open to everyone. A name on its own finds a free tag, not one in a
    /// vocabulary.
    ///
    /// ```
    /// use ckan::http::operation::TagShow;
    ///
    /// let show = TagShow::builder("jazz").vocabulary_id("genres").build();
    /// # let _ = show;
    /// ```
    TagShow, TagShowBuilder: "tag_show" -> Tag;
    start {
        /// The tag.
        id: TagRef,
    }
    optional {
        /// The tag's vocabulary. You don't need it when you give the tag by its id.
        #[builder(into)]
        vocabulary_id: VocabularyRef,
        /// Also returns the public datasets that have the tag, at most 1000, and no more than the site returns for a
        /// search. Private ones are left out, even for a sysadmin. To find all of them, use `package_search` with the
        /// `tags` field.
        ///
        /// For a tag in a vocabulary, CKAN finds no datasets, or answers with a `Search` error, if the vocabulary's
        /// name has a space or any character other than letters without accents, digits, `-` and `_`. After a
        /// vocabulary gets a new name, CKAN doesn't find a dataset until that dataset has been changed.
        #[builder(with = || true)]
        include_datasets: bool,
    }
}
