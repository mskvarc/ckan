//! `group_followee_count`: how many groups a user follows.

use crate::model::UserRef;

operation! {
    /// Counts the groups a user follows.
    ///
    /// Calls the `group_followee_count` action, which is open to everyone.
    ///
    /// ```
    /// use ckan::http::operation::GroupFolloweeCount;
    ///
    /// let call = GroupFolloweeCount::builder("ada").build();
    /// # let _ = call;
    /// ```
    GroupFolloweeCount, GroupFolloweeCountBuilder: "group_followee_count" -> u64;
    start {
        /// The user who follows.
        id: UserRef,
    }
}
