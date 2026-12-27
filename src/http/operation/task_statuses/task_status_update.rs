//! `task_status_update`: what became of a task.

use crate::model::{TaskStatus, TaskStatusDraft};

operation! {
    /// Saves what became of a task on a record. It changes the existing status, or creates one if there is none.
    ///
    /// Calls the `task_status_update` action, which only a sysadmin may use. Anyone can read the status.
    ///
    /// If the draft leaves out the state, the error or the time, they stay as they are. CKAN doesn't move the time
    /// forward by itself: set `last_updated` if the status should say when it was changed.
    ///
    /// ```
    /// use ckan::{http::operation::TaskStatusUpdate, model::TaskStatusDraft};
    ///
    /// let checked = TaskStatusDraft::builder()
    ///     .entity_id("a1b2")
    ///     .entity_type("resource")
    ///     .task_type("link-check")
    ///     .key("nightly")
    ///     .value("200")
    ///     .build();
    /// let update = TaskStatusUpdate::builder(&checked).build();
    /// # let _ = update;
    /// ```
    TaskStatusUpdate<'a>, TaskStatusUpdateBuilder: "task_status_update" -> TaskStatus;
    start {
        /// The status.
        #[serde(flatten)]
        draft: &'a TaskStatusDraft,
    }
}
