//! `user_follower_count`: how many users follow a user.

use crate::model::UserRef;

operation! {
    /// Counts the users who follow a user.
    ///
    /// Calls the `user_follower_count` action, which is open to everyone.
    ///
    /// ```
    /// use ckan::http::operation::UserFollowerCount;
    ///
    /// let call = UserFollowerCount::builder("ada").build();
    /// # let _ = call;
    /// ```
    UserFollowerCount, UserFollowerCountBuilder: "user_follower_count" -> u64;
    start {
        /// The user.
        id: UserRef,
    }
}
