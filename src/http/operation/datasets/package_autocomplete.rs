//! `package_autocomplete`: datasets that match what a user types.

use crate::model::DatasetSuggestion;

operation! {
    /// Suggests datasets whose name or title contains what a user has typed so far.
    ///
    /// Calls the `package_autocomplete` action.
    ///
    /// ```
    /// use ckan::http::operation::PackageAutocomplete;
    ///
    /// let suggest = PackageAutocomplete::builder("air qu").limit(5).build();
    /// # let _ = suggest;
    /// ```
    PackageAutocomplete, PackageAutocompleteBuilder: "package_autocomplete" -> Vec<DatasetSuggestion>;
    start {
        /// What the user has typed so far.
        q: String,
    }
    optional {
        /// The most datasets to return, 10 by default.
        limit: u32,
    }
}
