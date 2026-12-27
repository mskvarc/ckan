//! `organization_member_delete`: taking away a user's role in an organization.

use crate::model::{OrganizationRef, UserRef};

operation! {
    /// Takes away a user's role in an organization.
    ///
    /// Calls the `organization_member_delete` action, which is open to the organization's admins. It succeeds for a
    /// user who has no role there, and fails with an `Internal` error when there's no such organization.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationMemberDelete;
    ///
    /// let delete = OrganizationMemberDelete::builder("environment-agency", "ada").build();
    /// # let _ = delete;
    /// ```
    OrganizationMemberDelete, OrganizationMemberDeleteBuilder: "organization_member_delete" -> ();
    start {
        /// The organization.
        id: OrganizationRef,
        /// The user.
        username: UserRef,
    }
}
