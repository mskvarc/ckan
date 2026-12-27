//! `followee_list`: what a user follows.

use crate::model::{Followee, UserRef};

operation! {
    /// Lists everything a user follows (datasets, groups, organizations and other users), sorted by display name.
    ///
    /// Calls the `followee_list` action, which is open to that user and to sysadmins.
    ///
    /// ```
    /// use ckan::http::operation::FolloweeList;
    ///
    /// let call = FolloweeList::builder("ada").build();
    /// # let _ = call;
    /// ```
    FolloweeList, FolloweeListBuilder: "followee_list" -> Vec<Followee>;
    start {
        /// The user who follows.
        id: UserRef,
    }
    optional {
        /// Only items whose display name starts with this, ignoring case.
        #[builder(into)]
        q: String,
    }
}
