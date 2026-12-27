//! `group_delete`: deleting a group.

use crate::model::GroupRef;

operation! {
    /// Deletes a group. It's no longer listed, but a sysadmin can bring it back or purge it.
    ///
    /// Calls the `group_delete` action, which is open to the group's admins.
    ///
    /// What happens to the members depends on how you name the group. If you give its id, the users lose their roles
    /// and the datasets leave the group, although CKAN 2.12.2 keeps showing the group in them. If you give its name,
    /// the members stay in it, and are there again when a sysadmin brings it back.
    ///
    /// CKAN doesn't check that this is a group. Give it an organization and it deletes that, **even if it still has
    /// datasets**, which `organization_delete` would refuse. Organization names have their own type, which this call
    /// doesn't take, but ids don't.
    ///
    /// ```
    /// use ckan::http::operation::GroupDelete;
    ///
    /// let delete = GroupDelete::builder("water").build();
    /// # let _ = delete;
    /// ```
    GroupDelete, GroupDeleteBuilder: "group_delete" -> ();
    start {
        /// The group, by id or name.
        id: GroupRef,
    }
}
