//! `organization_autocomplete`: organizations that match what a user types.

use crate::model::OrganizationSuggestion;

operation! {
    /// Suggests organizations whose name or title contains what a user has typed so far.
    ///
    /// Calls the `organization_autocomplete` action.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationAutocomplete;
    ///
    /// let suggest = OrganizationAutocomplete::builder("env").limit(5).build();
    /// # let _ = suggest;
    /// ```
    OrganizationAutocomplete, OrganizationAutocompleteBuilder: "organization_autocomplete" -> Vec<OrganizationSuggestion>;
    start {
        /// What the user has typed so far.
        q: String,
    }
    optional {
        /// The most organizations to return, 20 by default.
        limit: u32,
    }
}
