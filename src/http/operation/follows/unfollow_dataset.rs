//! `unfollow_dataset`: no longer following a dataset.

use crate::model::DatasetRef;

operation! {
    /// Removes you from the followers of a dataset.
    ///
    /// Calls the `unfollow_dataset` action, which is open to any user. If you don't follow the dataset, CKAN 2.10
    /// answers with a `NotFound` error, and later releases with a success.
    ///
    /// ```
    /// use ckan::http::operation::UnfollowDataset;
    ///
    /// let call = UnfollowDataset::builder("air-quality-2025").build();
    /// # let _ = call;
    /// ```
    UnfollowDataset, UnfollowDatasetBuilder: "unfollow_dataset" -> ();
    start {
        /// The dataset.
        id: DatasetRef,
    }
}
