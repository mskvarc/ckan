//! `dataset_followee_count`: how many datasets a user follows.

use crate::model::UserRef;

operation! {
    /// Counts the datasets a user follows.
    ///
    /// Calls the `dataset_followee_count` action, which is open to everyone.
    ///
    /// **CKAN gets this wrong on every release**: it counts the groups the user follows instead of the datasets. For
    /// the right number, count the items that `dataset_followee_list` returns.
    ///
    /// ```
    /// use ckan::http::operation::DatasetFolloweeCount;
    ///
    /// let call = DatasetFolloweeCount::builder("ada").build();
    /// # let _ = call;
    /// ```
    DatasetFolloweeCount, DatasetFolloweeCountBuilder: "dataset_followee_count" -> u64;
    start {
        /// The user who follows.
        id: UserRef,
    }
}
