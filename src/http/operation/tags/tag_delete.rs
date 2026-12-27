//! `tag_delete`: deleting a tag.

use crate::model::{TagRef, VocabularyRef};

operation! {
    /// Deletes a tag for good and removes it from every dataset that has it.
    ///
    /// Calls the `tag_delete` action, which only a sysadmin may use.
    ///
    /// A name on its own means the free tag with that name. For a tag in a vocabulary, you need the vocabulary or the
    /// tag's id: if you leave the vocabulary out, the call **deletes the free tag of the same name**, if there is one.
    ///
    /// ```
    /// use ckan::http::operation::TagDelete;
    ///
    /// let delete = TagDelete::builder("jazz").vocabulary_id("genres").build();
    /// # let _ = delete;
    /// ```
    TagDelete, TagDeleteBuilder: "tag_delete" -> ();
    start {
        /// The tag.
        id: TagRef,
    }
    optional {
        /// The tag's vocabulary. You don't need it when you give the tag by its id.
        #[builder(into)]
        vocabulary_id: VocabularyRef,
    }
}
