//! `group_member_create`: giving a user a role in a group.

use crate::model::{Capacity, GroupRef, Membership, UserRef};

operation! {
    /// Gives a user a role in a group, replacing the one they have there.
    ///
    /// Calls the `group_member_create` action, which is open to the group's admins. Admins can't take away their own
    /// role.
    ///
    /// ```
    /// use ckan::{http::operation::GroupMemberCreate, model::Capacity};
    ///
    /// let create = GroupMemberCreate::builder("water", "ada")
    ///     .role(Capacity::Editor)
    ///     .build();
    /// # let _ = create;
    /// ```
    GroupMemberCreate, GroupMemberCreateBuilder: "group_member_create" -> Membership;
    start {
        /// The group.
        id: GroupRef,
        /// The user.
        username: UserRef,
    }
    required {
        /// The role: [`Capacity::Admin`], [`Capacity::Editor`] or [`Capacity::Member`]. CKAN refuses any role the site
        /// doesn't have.
        role: Capacity,
    }
}
