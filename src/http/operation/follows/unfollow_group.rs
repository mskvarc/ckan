//! `unfollow_group`: no longer following a group.

use crate::model::AnyGroupRef;

operation! {
    /// Removes you from the followers of a group or an organization.
    ///
    /// Calls the `unfollow_group` action, which is open to any user. If you don't follow the group or organization,
    /// CKAN 2.10 answers with a `NotFound` error, and later releases with a success.
    ///
    /// ```
    /// use ckan::http::operation::UnfollowGroup;
    ///
    /// let call = UnfollowGroup::builder("water").build();
    /// # let _ = call;
    /// ```
    UnfollowGroup, UnfollowGroupBuilder: "unfollow_group" -> ();
    start {
        /// The group or the organization.
        id: AnyGroupRef,
    }
}
