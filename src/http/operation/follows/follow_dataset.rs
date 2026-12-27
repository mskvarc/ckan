//! `follow_dataset`: following a dataset.

use crate::model::{DatasetRef, Follow};

operation! {
    /// Makes you a follower of a dataset.
    ///
    /// Calls the `follow_dataset` action, which is open to any user. If you already follow the dataset, CKAN 2.10
    /// answers with a validation error, and later releases return the follow that's already there.
    ///
    /// ```
    /// use ckan::http::operation::FollowDataset;
    ///
    /// let call = FollowDataset::builder("air-quality-2025").build();
    /// # let _ = call;
    /// ```
    FollowDataset, FollowDatasetBuilder: "follow_dataset" -> Follow;
    start {
        /// The dataset.
        id: DatasetRef,
    }
}
