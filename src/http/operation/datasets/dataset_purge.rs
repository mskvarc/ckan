//! `dataset_purge`: removing a dataset for good.

use crate::model::DatasetRef;

operation! {
    /// Removes a dataset for good, along with its resources.
    ///
    /// There's no way to bring it back. Calls the `dataset_purge` action, which only a sysadmin may use.
    ///
    /// ```
    /// use ckan::http::operation::DatasetPurge;
    ///
    /// let purge = DatasetPurge::builder("air-quality-2025").build();
    /// # let _ = purge;
    /// ```
    DatasetPurge, DatasetPurgeBuilder: "dataset_purge" -> ();
    start {
        /// The dataset.
        id: DatasetRef,
    }
}
