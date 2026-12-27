//! `user_show`: one user.

use crate::model::{User, UserRef};

operation! {
    /// Shows a user.
    ///
    /// Calls the `user_show` action, which is open to everyone unless the site hides its users from the public. It
    /// shows deleted users too.
    ///
    /// ```
    /// use ckan::http::operation::UserShow;
    ///
    /// let show = UserShow::builder("ada").include_datasets().build();
    /// # let _ = show;
    /// ```
    UserShow, UserShowBuilder: "user_show" -> User;
    start {
        /// The user.
        id: UserRef,
    }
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
