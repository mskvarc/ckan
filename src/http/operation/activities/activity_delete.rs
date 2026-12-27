//! `activity_delete`: deleting one activity.

use crate::{http::operation::activities::deletion, model::RecordId};

operation! {
    /// Deletes one activity.
    ///
    /// Calls the `activity_delete` action, available from CKAN 2.12. Only a sysadmin may use it. To delete many
    /// activities, there are separate operations:
    /// [`ActivityDeleteBetween`](crate::http::operation::ActivityDeleteBetween),
    /// [`ActivityDeleteOlderThan`](crate::http::operation::ActivityDeleteOlderThan),
    /// [`ActivityDeleteAllButLatest`](crate::http::operation::ActivityDeleteAllButLatest) and
    /// [`ActivityDeleteAll`](crate::http::operation::ActivityDeleteAll).
    ///
    /// ```
    /// use ckan::http::operation::ActivityDelete;
    ///
    /// let delete = ActivityDelete::builder("4a02ff0e-4410-479a-9865-bfff65bbec34").build();
    /// # let _ = delete;
    /// ```
    ActivityDelete, ActivityDeleteBuilder: "activity_delete" -> ();
    start {
        /// The activity.
        id: RecordId,
    }
    requirement |_call| deletion();
}
