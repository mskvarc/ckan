//! `organization_purge`: removing an organization for good.

use crate::model::OrganizationRef;

operation! {
    /// Removes an organization for good. You can't bring it back.
    ///
    /// Calls the `organization_purge` action, which only a sysadmin may use.
    ///
    /// As long as the organization has datasets, CKAN refuses with a validation error, unless the site allows datasets
    /// without an organization. It doesn't check that this is an organization, and purges a group as well.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationPurge;
    ///
    /// let purge = OrganizationPurge::builder("environment-agency").build();
    /// # let _ = purge;
    /// ```
    OrganizationPurge, OrganizationPurgeBuilder: "organization_purge" -> ();
    start {
        /// The organization, by id or name.
        id: OrganizationRef,
    }
}
