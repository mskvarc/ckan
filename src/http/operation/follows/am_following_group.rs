//! `am_following_group`: whether you follow a group.

use crate::model::AnyGroupRef;

operation! {
    /// Tells whether you follow a group or an organization.
    ///
    /// Calls the `am_following_group` action, which is open to any user. An anonymous call gets an `Authorization`
    /// error.
    ///
    /// ```
    /// use ckan::http::operation::AmFollowingGroup;
    ///
    /// let call = AmFollowingGroup::builder("water").build();
    /// # let _ = call;
    /// ```
    AmFollowingGroup, AmFollowingGroupBuilder: "am_following_group" -> bool;
    start {
        /// The group or the organization.
        id: AnyGroupRef,
    }
}
