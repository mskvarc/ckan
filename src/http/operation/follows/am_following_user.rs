//! `am_following_user`: whether you follow a user.

use crate::model::UserRef;

operation! {
    /// Tells whether you follow a user.
    ///
    /// Calls the `am_following_user` action, which is open to any user. An anonymous call gets an `Authorization`
    /// error.
    ///
    /// ```
    /// use ckan::http::operation::AmFollowingUser;
    ///
    /// let call = AmFollowingUser::builder("ada").build();
    /// # let _ = call;
    /// ```
    AmFollowingUser, AmFollowingUserBuilder: "am_following_user" -> bool;
    start {
        /// The user.
        id: UserRef,
    }
}
