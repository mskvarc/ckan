//! `tag_create`: a new tag in a vocabulary.

use crate::model::{RecordId, Tag, TagName, Unchecked};

operation! {
    /// Adds a tag to a vocabulary.
    ///
    /// Calls the `tag_create` action, which only a sysadmin may use. A free tag, which belongs to no vocabulary, is
    /// created when a dataset gets it. CKAN refuses a tag that the vocabulary already has.
    ///
    /// ```
    /// use ckan::http::operation::TagCreate;
    ///
    /// let genres = "1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4";
    /// let create = TagCreate::builder("jazz", genres).build();
    /// # let _ = create;
    /// ```
    TagCreate, TagCreateBuilder: "tag_create" -> Tag;
    start {
        /// The tag's name.
        name: Unchecked<TagName>,
        /// The vocabulary, by its id. CKAN refuses a name here.
        vocabulary_id: RecordId,
    }
}
