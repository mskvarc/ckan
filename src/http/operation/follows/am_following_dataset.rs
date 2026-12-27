//! `am_following_dataset`: whether you follow a dataset.

use crate::model::DatasetRef;

operation! {
    /// Tells whether you follow a dataset.
    ///
    /// Calls the `am_following_dataset` action, which is open to any user. An anonymous call gets an `Authorization`
    /// error.
    ///
    /// ```
    /// use ckan::http::operation::AmFollowingDataset;
    ///
    /// let call = AmFollowingDataset::builder("air-quality-2025").build();
    /// # let _ = call;
    /// ```
    AmFollowingDataset, AmFollowingDatasetBuilder: "am_following_dataset" -> bool;
    start {
        /// The dataset.
        id: DatasetRef,
    }
}
