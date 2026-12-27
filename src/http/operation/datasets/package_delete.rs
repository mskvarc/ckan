//! `package_delete`: deleting a dataset.

use crate::model::DatasetRef;

operation! {
    /// Deletes a dataset, which a sysadmin can still bring back or purge.
    ///
    /// Calls the `package_delete` action. You need to be allowed to edit the dataset. Afterwards the dataset is no
    /// longer listed or found.
    ///
    /// ```
    /// use ckan::http::operation::PackageDelete;
    ///
    /// let delete = PackageDelete::builder("air-quality-2025").build();
    /// # let _ = delete;
    /// ```
    PackageDelete, PackageDeleteBuilder: "package_delete" -> ();
    start {
        /// The dataset.
        id: DatasetRef,
    }
}
