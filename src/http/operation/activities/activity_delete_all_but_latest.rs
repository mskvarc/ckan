//! `activity_delete`: deleting all but the latest activities of each record.

use crate::http::operation::activities::deletion;
use jiff::civil::{DateTime, date};
use std::num::NonZeroU32;

operation! {
    /// Deletes every activity of the site except the latest ones about each record.
    ///
    /// Calls the `activity_delete` action with `keep`, available from CKAN 2.12. Only a sysadmin may use it. CKAN
    /// answers with a sentence in the site's language that includes the number of activities, which the crate doesn't
    /// read.
    ///
    /// CKAN documents `keep` as an exception to a range of time. **CKAN 2.12.2 doesn't look at the range then**: if
    /// even a single activity falls within it, all but the latest ones are deleted across the whole site. That's why no
    /// operation of the crate takes both, and why this one sends a range that every activity falls within.
    ///
    /// ```
    /// use ckan::http::operation::ActivityDeleteAllButLatest;
    /// use std::num::NonZeroU32;
    ///
    /// const TEN: NonZeroU32 = NonZeroU32::new(10).unwrap();
    ///
    /// let delete = ActivityDeleteAllButLatest::builder(TEN).build();
    /// # let _ = delete;
    /// ```
    ActivityDeleteAllButLatest, ActivityDeleteAllButLatestBuilder: "activity_delete" -> ();
    start {
        /// How many activities to keep for each record.
        keep: NonZeroU32,
    }
    constant {
        /// A time before every activity.
        start_date: DateTime = date(1970, 1, 1).at(0, 0, 0, 0),
        /// A time after every activity.
        end_date: DateTime = date(9999, 12, 31).at(0, 0, 0, 0),
    }
    requirement |_call| deletion();
}
