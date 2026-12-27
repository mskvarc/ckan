//! `tag_list`: the names of the tags.

use crate::model::{TagName, VocabularyRef};

operation! {
    /// Lists the names of a site's tags, in no particular order.
    ///
    /// Calls the `tag_list` action, which is open to everyone. Without a vocabulary, you get the free tags that are on
    /// a dataset, including those of private datasets, no matter who asks. CKAN returns all of them and has no limit
    /// here, but [`TagSearch`](crate::http::operation::TagSearch) does.
    ///
    /// ```
    /// use ckan::http::operation::TagList;
    ///
    /// let list = TagList::builder().query("water").build();
    /// # let _ = list;
    /// ```
    TagList, TagListBuilder: "tag_list" -> Vec<TagName>;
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
