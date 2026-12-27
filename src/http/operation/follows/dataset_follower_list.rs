//! `dataset_follower_list`: who follows a dataset.

use crate::model::{DatasetRef, User};

operation! {
    /// Lists the users who follow a dataset.
    ///
    /// Calls the `dataset_follower_list` action, which only a sysadmin may use.
    ///
    /// ```
    /// use ckan::http::operation::DatasetFollowerList;
    ///
    /// let call = DatasetFollowerList::builder("air-quality-2025").build();
    /// # let _ = call;
    /// ```
    DatasetFollowerList, DatasetFollowerListBuilder: "dataset_follower_list" -> Vec<User>;
    start {
        /// The dataset.
        id: DatasetRef,
    }
}
