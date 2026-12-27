//! `organization_followee_list`: the organizations a user follows.

use crate::model::{Organization, UserRef};

operation! {
    /// Lists the organizations a user follows.
    ///
    /// Calls the `organization_followee_list` action, which is open to that user and to sysadmins.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationFolloweeList;
    ///
    /// let call = OrganizationFolloweeList::builder("ada").build();
    /// # let _ = call;
    /// ```
    OrganizationFolloweeList, OrganizationFolloweeListBuilder: "organization_followee_list" -> Vec<Organization>;
    start {
        /// The user who follows.
        id: UserRef,
    }
}
