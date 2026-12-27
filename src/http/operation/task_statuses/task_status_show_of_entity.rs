//! `task_status_show`: the status of a task on a record.

use crate::model::{RecordId, TaskKey, TaskStatus, TaskType};

operation! {
    /// Shows the status of a task on a record.
    ///
    /// Calls the `task_status_show` action without an id. The action is **open to everyone**, even without a token.
    ///
    /// ```
    /// use ckan::http::operation::TaskStatusShowOfEntity;
    ///
    /// let pushed = TaskStatusShowOfEntity::builder("a1b2")
    ///     .task_type("datapusher")
    ///     .key("datapusher")
    ///     .build();
    /// # let _ = pushed;
    /// ```
    TaskStatusShowOfEntity, TaskStatusShowOfEntityBuilder: "task_status_show" -> TaskStatus;
    start {
        /// The record.
        entity_id: RecordId,
    }
    required {
        /// The kind of task.
        #[builder(into)]
        task_type: TaskType,
        /// What tells this status apart from others for the same task on the same record.
        #[builder(into)]
        key: TaskKey,
    }
}
