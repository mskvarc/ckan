//! `dashboard_activity_list`: what happened to everything you follow.

use crate::model::Activity;

activity_list! {
    /// Lists what happened to everything you follow, and what you did, latest first.
    ///
    /// Calls the `dashboard_activity_list` action, which is open to any user. It covers the datasets, groups,
    /// organizations and users you follow. Each activity's `is_new` says whether it happened after you last looked, and
    /// [`DashboardMarkActivitiesOld`](crate::http::operation::DashboardMarkActivitiesOld) is what sets that time. From
    /// a client's handle, the builder also has `pages()`, which returns all of them.
    ///
    /// ```
    /// use ckan::http::operation::DashboardActivityList;
    ///
    /// let list = DashboardActivityList::builder().limit(10).build();
    /// # let _ = list;
    /// ```
    DashboardActivityList, DashboardActivityListBuilder: "dashboard_activity_list";
}
