//! `dashboard_new_activities_count`: how much you haven't seen yet.

use crate::{http::operation::activities::activity, model::ActivityTime};

operation! {
    /// Counts the new activities in your dashboard.
    ///
    /// Calls the `dashboard_new_activities_count` action, which is open to any user. CKAN only counts among the
    /// activities that [`DashboardActivityList`](crate::http::operation::DashboardActivityList) returns with the same
    /// arguments, so the number is at most 31 unless `limit` is higher.
    ///
    /// ```
    /// use ckan::http::operation::DashboardNewActivitiesCount;
    ///
    /// let count = DashboardNewActivitiesCount::builder().limit(100).build();
    /// # let _ = count;
    /// ```
    DashboardNewActivitiesCount, DashboardNewActivitiesCountBuilder: "dashboard_new_activities_count" -> u64;
    optional {
        /// Only activities before this time.
        #[builder(into)]
        before: ActivityTime,
        /// Only activities after this time.
        #[builder(into)]
        after: ActivityTime,
        /// How many activities CKAN looks at to count the new ones: 31, unless the site is configured differently, and
        /// at most 100 on most sites. With 0 it looks at all of them.
        limit: u32,
        /// How many activities to skip at the start.
        offset: u32,
    }
    requirement |_call| activity();
}
