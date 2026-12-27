//! `unfollow_user`: no longer following a user.

use crate::model::UserRef;

operation! {
    /// Removes you from the followers of a user.
    ///
    /// Calls the `unfollow_user` action, which is open to any user. If you don't follow the user, CKAN 2.10 answers
    /// with a `NotFound` error, and later releases with a success.
    ///
    /// ```
    /// use ckan::http::operation::UnfollowUser;
    ///
    /// let call = UnfollowUser::builder("ada").build();
    /// # let _ = call;
    /// ```
    UnfollowUser, UnfollowUserBuilder: "unfollow_user" -> ();
    start {
        /// The user.
        id: UserRef,
    }
}
