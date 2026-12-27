//! `tag_autocomplete`: tags that match what a user has typed.

use crate::model::{TagName, VocabularyRef};

operation! {
    /// Suggests tags for what a user has typed, in no particular order.
    ///
    /// Calls the `tag_autocomplete` action, which is open to everyone. It finds the same tags as
    /// [`TagSearch`](crate::http::operation::TagSearch), but returns only their names.
    ///
    /// ```
    /// use ckan::http::operation::TagAutocomplete;
    ///
    /// let autocomplete = TagAutocomplete::builder("wat").limit(5).build();
    /// # let _ = autocomplete;
    /// ```
    TagAutocomplete, TagAutocompleteBuilder: "tag_autocomplete" -> Vec<TagName>;
    start {
        /// What the user has typed. A name matches if it has this text anywhere in it, ignoring case.
        query: String,
    }
    optional {
        /// Only tags in this vocabulary. Without one, only free tags are searched. If the vocabulary doesn't exist,
        /// CKAN finds nothing and doesn't say why.
        #[builder(into)]
        vocabulary_id: VocabularyRef,
        /// The most tags to return. By default CKAN returns all of them.
        limit: u32,
        /// How many tags to skip at the start.
        offset: u32,
    }
}
