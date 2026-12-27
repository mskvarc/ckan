//! `followee_count`: how much a user follows.

use crate::model::UserRef;

operation! {
    /// Counts everything a user follows: datasets, groups, organizations and other users.
    ///
    /// Calls the `followee_count` action, which is open to everyone.
    ///
    /// **CKAN gets this wrong on every release**: if you give the user by name, it returns the number of groups, and if
    /// you give the id, three times that number. For the right number, count the items that `followee_list` returns.
    ///
    /// ```
    /// use ckan::http::operation::FolloweeCount;
    ///
    /// let call = FolloweeCount::builder("ada").build();
    /// # let _ = call;
    /// ```
    FolloweeCount, FolloweeCountBuilder: "followee_count" -> u64;
    start {
        /// The user who follows.
        id: UserRef,
    }
}
