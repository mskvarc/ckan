//! `organization_follower_count`: how many users follow an organization.

use crate::model::OrganizationRef;

operation! {
    /// Counts the users who follow an organization.
    ///
    /// Calls the `organization_follower_count` action, which is open to everyone.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationFollowerCount;
    ///
    /// let call = OrganizationFollowerCount::builder("environment-agency").build();
    /// # let _ = call;
    /// ```
    OrganizationFollowerCount, OrganizationFollowerCountBuilder: "organization_follower_count" -> u64;
    start {
        /// The organization.
        id: OrganizationRef,
    }
}
