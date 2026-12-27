//! `activity_delete`: deleting activities older than a number of days.

use crate::http::operation::activities::deletion;
use std::num::NonZeroU32;

operation! {
    /// Deletes every activity of the site older than a number of days, whatever it's about.
    ///
    /// Calls the `activity_delete` action with `offset_days`, available from CKAN 2.12. Only a sysadmin may use it. If
    /// nothing is that old, the call does nothing. CKAN answers with a sentence in the site's language that includes
    /// the number of activities, which the crate doesn't read.
    ///
    /// ```
    /// use ckan::http::operation::ActivityDeleteOlderThan;
    /// use std::num::NonZeroU32;
    ///
    /// const YEAR: NonZeroU32 = NonZeroU32::new(365).unwrap();
    ///
    /// let delete = ActivityDeleteOlderThan::builder(YEAR).build();
    /// # let _ = delete;
    /// ```
    ActivityDeleteOlderThan, ActivityDeleteOlderThanBuilder: "activity_delete" -> ();
    start {
        /// How many days.
        offset_days: NonZeroU32,
    }
    optional {
        /// Deletes this many activities at a time, which works better on a site with millions of them. If the call
        /// fails partway, the ones already deleted are gone.
        batch_size: u32,
    }
    requirement |_call| deletion();
}
