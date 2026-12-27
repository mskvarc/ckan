//! `tag_list`: the tags with their fields.

use crate::model::{Tag, VocabularyRef};

operation! {
    /// Lists a site's tags with their ids and their vocabulary, in no particular order.
    ///
    /// Calls the `tag_list` action with `all_fields`, which is open to everyone. It finds the same tags as
    /// [`TagList`](crate::http::operation::TagList).
    ///
    /// ```
    /// use ckan::http::operation::TagListAllFields;
    ///
    /// let list = TagListAllFields::builder().vocabulary_id("genres").build();
    /// # let _ = list;
    /// ```
    TagListAllFields, TagListAllFieldsBuilder: "tag_list" -> Vec<Tag>;
    constant {
        /// Asks for more than the names.
        all_fields: bool = true,
    }
    optional {
        /// Only tags with this text in their name, ignoring case. With this set, CKAN also lists tags that no dataset
        /// uses any more, and it ignores text that's only spaces.
        #[builder(into)]
        query: String,
        /// Only tags in this vocabulary, whether or not a dataset uses them. If the vocabulary doesn't exist, the call
        /// fails, but together with a `query` it returns no tags and no error.
        #[builder(into)]
        vocabulary_id: VocabularyRef,
    }
}
