//! `user_delete`: deleting a user.

use crate::model::UserRef;

operation! {
    /// Deletes a user, who can no longer sign in and has no role in any group or dataset.
    ///
    /// Calls the `user_delete` action, which only a sysadmin may use. To bring the user back, without the roles, send a
    /// patch with the state [`State::Active`](crate::model::State::Active). CKAN has no action that removes a user for
    /// good.
    ///
    /// ```
    /// use ckan::http::operation::UserDelete;
    ///
    /// let delete = UserDelete::builder("ada").build();
    /// # let _ = delete;
    /// ```
    UserDelete, UserDeleteBuilder: "user_delete" -> ();
    start {
        /// The user.
        id: UserRef,
    }
}
