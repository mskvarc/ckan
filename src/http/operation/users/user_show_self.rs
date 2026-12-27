//! `user_show`: the user behind your token.

use crate::model::User;

operation! {
    /// Shows the user your token belongs to.
    ///
    /// Calls the `user_show` action without a user. An anonymous call gets a `NotFound` error, and so does one with a
    /// token the site doesn't know, so this also tells you whether a token works.
    ///
    /// ```
    /// use ckan::http::operation::UserShowSelf;
    ///
    /// let show = UserShowSelf::builder().build();
    /// # let _ = show;
    /// ```
    UserShowSelf, UserShowSelfBuilder: "user_show" -> User;
    optional {
        /// Returns the datasets the user created, at most 50. The user and sysadmins also get the private ones and the
        /// drafts.
        #[builder(name = include_datasets, with = || true)]
        #[serde(rename = "include_datasets")]
        datasets: bool,
        /// Counts the user's followers.
        #[builder(name = include_num_followers, with = || true)]
        #[serde(rename = "include_num_followers")]
        num_followers: bool,
        /// Returns what the site stores of the password. This is for sysadmins, and CKAN silently leaves it out for
        /// anyone else.
        #[builder(name = include_password_hash, with = || true)]
        #[serde(rename = "include_password_hash")]
        password_hash: bool,
        /// Returns the data that plugins keep with the user. This is for sysadmins, and CKAN silently leaves it out for
        /// anyone else.
        #[builder(name = include_plugin_extras, with = || true)]
        #[serde(rename = "include_plugin_extras")]
        plugin_extras: bool,
    }
}
