//! `task_status_delete`: deleting a task status.

use crate::model::RecordId;

operation! {
    /// Deletes a task status.
    ///
    /// Calls the `task_status_delete` action, which only a sysadmin may use.
    ///
    /// ```
    /// use ckan::http::operation::TaskStatusDelete;
    ///
    /// let delete = TaskStatusDelete::builder("2ee722be-f3c1-4565-a900-2a431e728a01").build();
    /// # let _ = delete;
    /// ```
    TaskStatusDelete, TaskStatusDeleteBuilder: "task_status_delete" -> ();
    start {
        /// The status, by its id.
        id: RecordId,
    }
}
