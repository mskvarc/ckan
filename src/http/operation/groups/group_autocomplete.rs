//! `group_autocomplete`: groups that match what a user types.

use crate::model::GroupSuggestion;

operation! {
    /// Suggests groups whose name or title contains what a user has typed so far.
    ///
    /// Calls the `group_autocomplete` action.
    ///
    /// ```
    /// use ckan::http::operation::GroupAutocomplete;
    ///
    /// let suggest = GroupAutocomplete::builder("wat").limit(5).build();
    /// # let _ = suggest;
    /// ```
    GroupAutocomplete, GroupAutocompleteBuilder: "group_autocomplete" -> Vec<GroupSuggestion>;
    start {
        /// What the user has typed so far.
        q: String,
    }
    optional {
        /// The most groups to return, 20 by default.
        limit: u32,
    }
}
