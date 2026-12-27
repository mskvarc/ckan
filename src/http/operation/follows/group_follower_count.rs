//! `group_follower_count`: how many users follow a group.

use crate::model::GroupRef;

operation! {
    /// Counts the users who follow a group.
    ///
    /// Calls the `group_follower_count` action, which is open to everyone.
    ///
    /// ```
    /// use ckan::http::operation::GroupFollowerCount;
    ///
    /// let call = GroupFollowerCount::builder("water").build();
    /// # let _ = call;
    /// ```
    GroupFollowerCount, GroupFollowerCountBuilder: "group_follower_count" -> u64;
    start {
        /// The group.
        id: GroupRef,
    }
}
