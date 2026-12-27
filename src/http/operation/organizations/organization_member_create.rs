//! `organization_member_create`: giving a user a role in an organization.

use crate::model::{Capacity, Membership, OrganizationRef, UserRef};

operation! {
    /// Gives a user a role in an organization, replacing the one they have there.
    ///
    /// Calls the `organization_member_create` action, which is open to the organization's admins. Admins can't take
    /// away their own role.
    ///
    /// ```
    /// use ckan::{http::operation::OrganizationMemberCreate, model::Capacity};
    ///
    /// let create = OrganizationMemberCreate::builder("environment-agency", "ada")
    ///     .role(Capacity::Editor)
    ///     .build();
    /// # let _ = create;
    /// ```
    OrganizationMemberCreate, OrganizationMemberCreateBuilder: "organization_member_create" -> Membership;
    start {
        /// The organization.
        id: OrganizationRef,
        /// The user.
        username: UserRef,
    }
    required {
        /// The role: [`Capacity::Admin`], [`Capacity::Editor`] or [`Capacity::Member`]. CKAN refuses any role the site
        /// doesn't have.
        role: Capacity,
    }
}
