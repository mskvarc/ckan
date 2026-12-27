//! `resource_delete`: removing a resource from its dataset.

use crate::model::RecordId;

operation! {
    /// Removes a resource from its dataset.
    ///
    /// Calls the `resource_delete` action. You need to be allowed to edit the dataset.
    ///
    /// The call starts from the site's search index, so it shares the problems of
    /// [`PackagePatch`](crate::http::operation::PackagePatch): it **removes a relationship** of the dataset that isn't
    /// in the index yet, and on CKAN 2.12.2 it moves a dataset back if `package_owner_org_update` has moved it.
    ///
    /// ```
    /// use ckan::http::operation::ResourceDelete;
    ///
    /// let delete = ResourceDelete::builder("a1b2").build();
    /// # let _ = delete;
    /// ```
    ResourceDelete, ResourceDeleteBuilder: "resource_delete" -> ();
    start {
        /// The resource.
        id: RecordId,
    }
}
