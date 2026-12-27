//! `user_followee_list`: the users a user follows.

use crate::model::{User, UserRef};

operation! {
    /// Lists the users a user follows.
    ///
    /// Calls the `user_followee_list` action, which is open to that user and to sysadmins.
    ///
    /// ```
    /// use ckan::http::operation::UserFolloweeList;
    ///
    /// let call = UserFolloweeList::builder("ada").build();
    /// # let _ = call;
    /// ```
    UserFolloweeList, UserFolloweeListBuilder: "user_followee_list" -> Vec<User>;
    start {
        /// The user who follows.
        id: UserRef,
    }
}
