//! `organization_follower_list`: who follows an organization.

use crate::model::{OrganizationRef, User};

operation! {
    /// Lists the users who follow an organization.
    ///
    /// Calls the `organization_follower_list` action, which only a sysadmin may use.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationFollowerList;
    ///
    /// let call = OrganizationFollowerList::builder("environment-agency").build();
    /// # let _ = call;
    /// ```
    OrganizationFollowerList, OrganizationFollowerListBuilder: "organization_follower_list" -> Vec<User>;
    start {
        /// The organization.
        id: OrganizationRef,
    }
}
