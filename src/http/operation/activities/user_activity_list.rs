//! `user_activity_list`: what a user did.

use crate::model::{Activity, UserRef};

activity_list! {
    /// Lists what a user did, and what others did to the user, latest first.
    ///
    /// Calls the `user_activity_list` action. You need to be allowed to see the user. From a client's handle, the
    /// builder also has `pages()`, which returns all of them.
    ///
    /// ```
    /// use ckan::http::operation::UserActivityList;
    ///
    /// let list = UserActivityList::builder("ada").limit(10).build();
    /// # let _ = list;
    /// ```
    UserActivityList, UserActivityListBuilder: "user_activity_list";
    start {
        /// The user.
        id: UserRef,
    }
}
