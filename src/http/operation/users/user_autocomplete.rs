//! `user_autocomplete`: users who match what someone types.

use crate::model::UserSuggestion;

operation! {
    /// Suggests users whose name or full name contains what someone has typed so far.
    ///
    /// Calls the `user_autocomplete` action, which is open to everyone unless the site hides its users from the public.
    /// From CKAN 2.11 on, a sysadmin also finds users by their e-mail address.
    ///
    /// ```
    /// use ckan::http::operation::UserAutocomplete;
    ///
    /// let suggest = UserAutocomplete::builder("ad").limit(5).build();
    /// # let _ = suggest;
    /// ```
    UserAutocomplete, UserAutocompleteBuilder: "user_autocomplete" -> Vec<UserSuggestion>;
    start {
        /// What has been typed so far.
        q: String,
    }
    optional {
        /// The most users to return, 20 by default.
        limit: u32,
        /// Leaves you out of the suggestions.
        #[builder(with = || true)]
        ignore_self: bool,
    }
}
