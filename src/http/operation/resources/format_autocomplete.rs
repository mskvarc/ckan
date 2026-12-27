//! `format_autocomplete`: formats that match what a user types.

use crate::model::ResourceFormat;

operation! {
    /// Suggests formats that contain what a user has typed so far, out of those the site's resources have.
    ///
    /// Calls the `format_autocomplete` action, which returns the formats in lowercase, those with the most resources
    /// first.
    ///
    /// ```
    /// use ckan::http::operation::FormatAutocomplete;
    ///
    /// let suggest = FormatAutocomplete::builder("cs").build();
    /// # let _ = suggest;
    /// ```
    FormatAutocomplete, FormatAutocompleteBuilder: "format_autocomplete" -> Vec<ResourceFormat>;
    start {
        /// What the user has typed so far.
        q: String,
    }
    optional {
        /// The most formats to return, 5 by default.
        limit: u32,
    }
}
