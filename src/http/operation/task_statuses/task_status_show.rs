//! `task_status_show`: one task status.

use crate::model::{RecordId, TaskStatus};

operation! {
    /// Shows a task status by its id.
    ///
    /// Calls the `task_status_show` action, which is **open to everyone**, even without a token, so a status is no
    /// place for a secret. [`TaskStatusShowOfEntity`](crate::http::operation::TaskStatusShowOfEntity) finds a status by
    /// its record, its task and its key.
    ///
    /// ```
    /// use ckan::http::operation::TaskStatusShow;
    ///
    /// let show = TaskStatusShow::builder("2ee722be-f3c1-4565-a900-2a431e728a01").build();
    /// # let _ = show;
    /// ```
    TaskStatusShow, TaskStatusShowBuilder: "task_status_show" -> TaskStatus;
    start {
        /// The status.
        id: RecordId,
    }
}
