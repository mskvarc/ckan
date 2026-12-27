//! `package_owner_org_update`: moving a dataset to another organization.

use crate::model::{DatasetRef, OrganizationRef};

operation! {
    /// Moves a dataset to another organization.
    ///
    /// Calls the `package_owner_org_update` action, which only a sysadmin may use.
    ///
    /// CKAN 2.12.2 doesn't update its search index after this call, so `package_show` and `package_search` keep
    /// returning the old organization, and the next `package_patch` moves the dataset back. A `package_patch` with a
    /// new `owner_org` moves a dataset on every release and has neither problem.
    ///
    /// ```
    /// use ckan::http::operation::PackageOwnerOrgUpdate;
    ///
    /// let move_away = PackageOwnerOrgUpdate::builder("air-quality-2025", "statistics-office").build();
    /// # let _ = move_away;
    /// ```
    PackageOwnerOrgUpdate, PackageOwnerOrgUpdateBuilder: "package_owner_org_update" -> ();
    start {
        /// The dataset.
        id: DatasetRef,
        /// The organization to move it to.
        organization_id: OrganizationRef,
    }
}
