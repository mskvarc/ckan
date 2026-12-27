//! `group_purge`: removing a group for good.

use crate::model::GroupRef;

operation! {
    /// Removes a group for good. You can't bring it back.
    ///
    /// Calls the `group_purge` action, which only a sysadmin may use. The datasets stay, but no longer belong to the
    /// group.
    ///
    /// CKAN doesn't check that this is a group. Give it an organization and it purges that, **even if it still has
    /// datasets**. They then belong to an organization that doesn't exist, and no patch can change them until it gives
    /// them another one. Organization names have their own type, which this call doesn't take, but ids don't.
    ///
    /// ```
    /// use ckan::http::operation::GroupPurge;
    ///
    /// let purge = GroupPurge::builder("water").build();
    /// # let _ = purge;
    /// ```
    GroupPurge, GroupPurgeBuilder: "group_purge" -> ();
    start {
        /// The group, by id or name.
        id: GroupRef,
    }
}
