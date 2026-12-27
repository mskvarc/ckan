//! `follow_user`: following a user.

use crate::model::{Follow, UserRef};

operation! {
    /// Makes you a follower of a user.
    ///
    /// Calls the `follow_user` action, which is open to any user. If you already follow the user, CKAN 2.10 answers
    /// with a validation error, and later releases return the follow that's already there. You can't follow yourself.
    ///
    /// ```
    /// use ckan::http::operation::FollowUser;
    ///
    /// let call = FollowUser::builder("ada").build();
    /// # let _ = call;
    /// ```
    FollowUser, FollowUserBuilder: "follow_user" -> Follow;
    start {
        /// The user.
        id: UserRef,
    }
}
