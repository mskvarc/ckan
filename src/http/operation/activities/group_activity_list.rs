//! `group_activity_list`: what happened to a group.

use crate::model::{Activity, ActivityType, GroupRef, List};

activity_list! {
    /// Lists what happened to a group and its public datasets, latest first.
    ///
    /// Calls the `group_activity_list` action. You need to be allowed to see the group's activities. From a client's
    /// handle, the builder also has `pages()`, which returns all of them.
    ///
    /// ```
    /// use ckan::http::operation::GroupActivityList;
    ///
    /// let list = GroupActivityList::builder("water").limit(10).build();
    /// # let _ = list;
    /// ```
    GroupActivityList, GroupActivityListBuilder: "group_activity_list";
    start {
        /// The group.
        id: GroupRef,
    }
    optional {
        /// Only activities of these types. An empty list means no condition.
        #[builder(into)]
        activity_types: List<ActivityType>,
        /// Also returns activities of users the site hides, such as its own programs. This is for sysadmins, and CKAN
        /// ignores it for anyone else.
        #[builder(with = || true)]
        include_hidden_activity: bool,
    }
}
