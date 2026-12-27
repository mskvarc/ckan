//! `group_follower_list`: who follows a group.

use crate::model::{GroupRef, User};

operation! {
    /// Lists the users who follow a group.
    ///
    /// Calls the `group_follower_list` action, which only a sysadmin may use.
    ///
    /// ```
    /// use ckan::http::operation::GroupFollowerList;
    ///
    /// let call = GroupFollowerList::builder("water").build();
    /// # let _ = call;
    /// ```
    GroupFollowerList, GroupFollowerListBuilder: "group_follower_list" -> Vec<User>;
    start {
        /// The group.
        id: GroupRef,
    }
}
