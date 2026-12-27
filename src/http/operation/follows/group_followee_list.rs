//! `group_followee_list`: the groups a user follows.

use crate::model::{Group, UserRef};

operation! {
    /// Lists the groups a user follows.
    ///
    /// Calls the `group_followee_list` action, which is open to that user and to sysadmins.
    ///
    /// ```
    /// use ckan::http::operation::GroupFolloweeList;
    ///
    /// let call = GroupFolloweeList::builder("ada").build();
    /// # let _ = call;
    /// ```
    GroupFolloweeList, GroupFolloweeListBuilder: "group_followee_list" -> Vec<Group>;
    start {
        /// The user who follows.
        id: UserRef,
    }
}
