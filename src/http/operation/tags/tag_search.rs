//! `tag_search`: finding tags by parts of their name.

use crate::model::{FoundTags, List, VocabularyRef};

operation! {
    /// Searches for tags by parts of their name.
    ///
    /// Calls the `tag_search` action, which is open to everyone. It also finds tags of private datasets, and tags that
    /// no dataset uses any more.
    ///
    /// CKAN returns the tags in no particular order. With a `limit` and an `offset`, one tag may show up on two pages
    /// and another on none, so there's no `pages()` here.
    ///
    /// ```
    /// use ckan::http::operation::TagSearch;
    ///
    /// let search = TagSearch::builder(["water", "quality"]).limit(20).build();
    /// # let _ = search;
    /// ```
    TagSearch, TagSearchBuilder: "tag_search" -> FoundTags;
    start {
        /// The texts to look for. A name has to contain all of them, ignoring case. If you give none, CKAN finds
        /// nothing.
        query: List<String>,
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
