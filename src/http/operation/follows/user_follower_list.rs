//! `user_follower_list`: who follows a user.

use crate::model::{User, UserRef};

operation! {
    /// Lists the users who follow a user.
    ///
    /// Calls the `user_follower_list` action, which only a sysadmin may use.
    ///
    /// ```
    /// use ckan::http::operation::UserFollowerList;
    ///
    /// let call = UserFollowerList::builder("ada").build();
    /// # let _ = call;
    /// ```
    UserFollowerList, UserFollowerListBuilder: "user_follower_list" -> Vec<User>;
    start {
        /// The user.
        id: UserRef,
    }
}
