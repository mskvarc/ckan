//! `task_status_update_many`: what became of several tasks.

use crate::model::{List, TaskStatusDraft, UpdatedTaskStatuses};

operation! {
    /// Saves what became of several tasks. It treats each status the way
    /// [`TaskStatusUpdate`](crate::http::operation::TaskStatusUpdate) does.
    ///
    /// Calls the `task_status_update_many` action, which only a sysadmin may use. If CKAN refuses one of them, it has
    /// already **saved the ones before it**, and leaves out the ones after it.
    ///
    /// ```
    /// use ckan::{http::operation::TaskStatusUpdateMany, model::TaskStatusDraft};
    ///
    /// let checked = |resource: &str| {
    ///     TaskStatusDraft::builder()
    ///         .entity_id(resource)
    ///         .entity_type("resource")
    ///         .task_type("link-check")
    ///         .key("nightly")
    ///         .value("200")
    ///         .build()
    /// };
    /// let update = TaskStatusUpdateMany::builder(["a1b2", "c3d4"].map(checked)).build();
    /// # let _ = update;
    /// ```
    TaskStatusUpdateMany, TaskStatusUpdateManyBuilder: "task_status_update_many" -> UpdatedTaskStatuses;
    start {
        /// The statuses.
        data: List<TaskStatusDraft>,
    }
}
