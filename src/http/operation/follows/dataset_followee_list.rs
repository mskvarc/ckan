//! `dataset_followee_list`: the datasets a user follows.

use crate::model::{Dataset, UserRef};

operation! {
    /// Lists the datasets a user follows, except those you aren't allowed to see.
    ///
    /// Calls the `dataset_followee_list` action, which is open to that user and to sysadmins.
    ///
    /// ```
    /// use ckan::http::operation::DatasetFolloweeList;
    ///
    /// let call = DatasetFolloweeList::builder("ada").build();
    /// # let _ = call;
    /// ```
    DatasetFolloweeList, DatasetFolloweeListBuilder: "dataset_followee_list" -> Vec<Dataset>;
    start {
        /// The user who follows.
        id: UserRef,
    }
}
