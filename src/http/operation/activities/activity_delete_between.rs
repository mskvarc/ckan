//! `activity_delete`: deleting the activities in a range of time.

use crate::http::operation::activities::deletion;
use jiff::civil::DateTime;

operation! {
    /// Deletes every activity of the site between two times, whatever it's about.
    ///
    /// Calls the `activity_delete` action with a range, available from CKAN 2.12. Only a sysadmin may use it. If
    /// nothing happened in that time, the call does nothing. CKAN answers with a sentence in the site's language that
    /// includes the number of activities, which the crate doesn't read.
    ///
    /// ```
    /// use ckan::http::operation::ActivityDeleteBetween;
    /// use jiff::civil::date;
    ///
    /// let delete = ActivityDeleteBetween::builder(
    ///     date(2019, 1, 1).at(0, 0, 0, 0),
    ///     date(2020, 1, 1).at(0, 0, 0, 0),
    /// )
    /// .build();
    /// # let _ = delete;
    /// ```
    ActivityDeleteBetween, ActivityDeleteBetweenBuilder: "activity_delete" -> ();
    start {
        /// The time from which activities are deleted, in UTC.
        start_date: DateTime,
        /// The time up to which activities are deleted, in UTC. CKAN refuses a time before the start.
        end_date: DateTime,
    }
    optional {
        /// Deletes this many activities at a time, which works better on a site with millions of them. If the call
        /// fails partway, the ones already deleted are gone.
        batch_size: u32,
    }
    requirement |_call| deletion();
}
