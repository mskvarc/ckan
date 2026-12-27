//! `activity_delete_all`: deleting every activity of a site.

use crate::http::operation::activities::deletion;

operation! {
    /// Deletes **every activity** of the site.
    ///
    /// Calls the `activity_delete_all` action, available from CKAN 2.12. Only a sysadmin may use it. CKAN answers with
    /// a sentence in the site's language that includes the number of activities, which the crate doesn't read.
    ///
    /// ```
    /// use ckan::http::operation::ActivityDeleteAll;
    ///
    /// let delete = ActivityDeleteAll::builder().build();
    /// # let _ = delete;
    /// ```
    ActivityDeleteAll, ActivityDeleteAllBuilder: "activity_delete_all" -> ();
    optional {
        /// How many activities to delete at a time, 50000 by default. If the call fails partway, the ones already
        /// deleted are gone.
        batch_size: u32,
    }
    requirement |_call| deletion();
}
