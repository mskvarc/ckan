//! `organization_followee_count`: how many organizations a user follows.

use crate::model::UserRef;

operation! {
    /// Counts the organizations a user follows.
    ///
    /// Calls the `organization_followee_count` action, which is open to everyone.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationFolloweeCount;
    ///
    /// let call = OrganizationFolloweeCount::builder("ada").build();
    /// # let _ = call;
    /// ```
    OrganizationFolloweeCount, OrganizationFolloweeCountBuilder: "organization_followee_count" -> u64;
    start {
        /// The user who follows.
        id: UserRef,
    }
}
