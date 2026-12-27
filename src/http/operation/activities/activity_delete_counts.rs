//! `activity_delete_counts`: how many activities a site has.

use crate::{http::operation::activities::deletion, model::ActivityCounts};

operation! {
    /// Counts the site's activities by their age, without deleting any.
    ///
    /// Calls the `activity_delete_counts` action, available from CKAN 2.12. Only a sysadmin may use it.
    ///
    /// ```
    /// use ckan::http::operation::ActivityDeleteCounts;
    ///
    /// let counts = ActivityDeleteCounts::builder().build();
    /// # let _ = counts;
    /// ```
    ActivityDeleteCounts, ActivityDeleteCountsBuilder: "activity_delete_counts" -> ActivityCounts;
    requirement |_call| deletion();
}
