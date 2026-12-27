//! `group_member_delete`: taking away a user's role in a group.

use crate::model::{GroupRef, UserRef};

operation! {
    /// Takes away a user's role in a group.
    ///
    /// Calls the `group_member_delete` action, which is open to the group's admins. It succeeds for a user who has no
    /// role there, and fails with an `Internal` error when there's no such group.
    ///
    /// ```
    /// use ckan::http::operation::GroupMemberDelete;
    ///
    /// let delete = GroupMemberDelete::builder("water", "ada").build();
    /// # let _ = delete;
    /// ```
    GroupMemberDelete, GroupMemberDeleteBuilder: "group_member_delete" -> ();
    start {
        /// The group.
        id: GroupRef,
        /// The user.
        username: UserRef,
    }
}
