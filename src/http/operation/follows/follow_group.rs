//! `follow_group`: following a group.

use crate::model::{AnyGroupRef, Follow};

operation! {
    /// Makes you a follower of a group or an organization.
    ///
    /// Calls the `follow_group` action, which is open to any user. If you already follow the group or organization,
    /// CKAN 2.10 answers with a validation error, and later releases return the follow that's already there.
    ///
    /// ```
    /// use ckan::http::operation::FollowGroup;
    ///
    /// let call = FollowGroup::builder("water").build();
    /// # let _ = call;
    /// ```
    FollowGroup, FollowGroupBuilder: "follow_group" -> Follow;
    start {
        /// The group or the organization.
        id: AnyGroupRef,
    }
}
