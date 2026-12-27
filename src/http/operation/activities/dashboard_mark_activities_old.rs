//! `dashboard_mark_activities_old`: a dashboard with nothing new in it.

use crate::http::operation::activities::activity;

operation! {
    /// Marks every activity in your dashboard as seen.
    ///
    /// Calls the `dashboard_mark_activities_old` action, which is open to any user.
    ///
    /// ```
    /// use ckan::http::operation::DashboardMarkActivitiesOld;
    ///
    /// let mark = DashboardMarkActivitiesOld::builder().build();
    /// # let _ = mark;
    /// ```
    DashboardMarkActivitiesOld, DashboardMarkActivitiesOldBuilder: "dashboard_mark_activities_old" -> ();
    requirement |_call| activity();
}
