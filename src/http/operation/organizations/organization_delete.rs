//! `organization_delete`: deleting an organization.

use crate::model::OrganizationRef;

operation! {
    /// Deletes an organization. It's no longer listed, but a sysadmin can bring it back or purge it.
    ///
    /// Calls the `organization_delete` action, which is open to the organization's admins. As long as the organization
    /// has datasets, CKAN refuses with a validation error, unless the site allows datasets without an organization. In
    /// that case they stay, and belong to none.
    ///
    /// What happens to the users depends on how you name the organization. If you give its id, they lose their roles.
    /// If you give its name, they keep them, and have them again when a sysadmin brings it back.
    ///
    /// CKAN doesn't check that this is an organization, and deletes a group as well.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationDelete;
    ///
    /// let delete = OrganizationDelete::builder("environment-agency").build();
    /// # let _ = delete;
    /// ```
    OrganizationDelete, OrganizationDeleteBuilder: "organization_delete" -> ();
    start {
        /// The organization, by id or name.
        id: OrganizationRef,
    }
}
