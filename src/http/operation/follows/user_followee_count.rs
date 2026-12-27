//! `user_followee_count`: how many users a user follows.

use crate::model::UserRef;

operation! {
    /// Counts the users a user follows.
    ///
    /// Calls the `user_followee_count` action, which is open to everyone.
    ///
    /// **CKAN gets this wrong on every release**: it counts the groups the user follows instead of the users. For the
    /// right number, count the items that `user_followee_list` returns.
    ///
    /// ```
    /// use ckan::http::operation::UserFolloweeCount;
    ///
    /// let call = UserFolloweeCount::builder("ada").build();
    /// # let _ = call;
    /// ```
    UserFolloweeCount, UserFolloweeCountBuilder: "user_followee_count" -> u64;
    start {
        /// The user who follows.
        id: UserRef,
    }
}
