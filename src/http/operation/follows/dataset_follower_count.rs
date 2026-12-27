//! `dataset_follower_count`: how many users follow a dataset.

use crate::model::DatasetRef;

operation! {
    /// Counts the users who follow a dataset.
    ///
    /// Calls the `dataset_follower_count` action, which is open to everyone.
    ///
    /// ```
    /// use ckan::http::operation::DatasetFollowerCount;
    ///
    /// let call = DatasetFollowerCount::builder("air-quality-2025").build();
    /// # let _ = call;
    /// ```
    DatasetFollowerCount, DatasetFollowerCountBuilder: "dataset_follower_count" -> u64;
    start {
        /// The dataset.
        id: DatasetRef,
    }
}
