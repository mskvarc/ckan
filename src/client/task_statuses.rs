//! Calls for working with task statuses.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        TaskStatusDelete,
        TaskStatusShow,
        TaskStatusShowOfEntity,
        TaskStatusUpdate,
        TaskStatusUpdateMany,
        builders::{TaskStatusDeleteBuilder, TaskStatusShowBuilder, TaskStatusShowOfEntityBuilder, TaskStatusUpdateBuilder, TaskStatusUpdateManyBuilder},
    },
    model::{List, RecordId, TaskStatusDraft},
};

/// Calls for working with task statuses, from [`Client::task_statuses`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, Transport};
///
/// async fn is_pushed<T: Transport>(client: &Client<T>, resource: &str) -> Result<bool> {
///     let status = client
///         .task_statuses()
///         .show_of_entity(resource)
///         .task_type("datapusher")
///         .key("datapusher")
///         .send()
///         .await?;
///     Ok(status
///         .state
///         .is_some_and(|state| state.as_str() == "complete"))
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct TaskStatuses<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> TaskStatuses<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> TaskStatuses<'c, T, M> {
        TaskStatuses { client }
    }

    /// Shows a task status by its id: `task_status_show`. Anyone may call it.
    pub fn show(&self, status: impl Into<RecordId>) -> TaskStatusShowBuilder<&'c Client<T, M>> {
        TaskStatusShow::by(self.client, status)
    }

    /// Shows the status of a task on a record: `task_status_show` without an id. Anyone may call it.
    pub fn show_of_entity(&self, record: impl Into<RecordId>) -> TaskStatusShowOfEntityBuilder<&'c Client<T, M>> {
        TaskStatusShowOfEntity::by(self.client, record)
    }

    /// Changes a task status, or creates one: `task_status_update`. Sysadmins only.
    ///
    /// The time stays as it is unless the draft sets one.
    pub fn update<'a>(&self, draft: &'a TaskStatusDraft) -> TaskStatusUpdateBuilder<'a, &'c Client<T, M>> {
        TaskStatusUpdate::by(self.client, draft)
    }

    /// Changes or creates several task statuses: `task_status_update_many`. Sysadmins only.
    ///
    /// If CKAN refuses one of them, the ones before it are already saved.
    pub fn update_many(&self, drafts: impl Into<List<TaskStatusDraft>>) -> TaskStatusUpdateManyBuilder<&'c Client<T, M>> {
        TaskStatusUpdateMany::by(self.client, drafts)
    }

    /// Deletes a task status: `task_status_delete`. Sysadmins only.
    pub fn delete(&self, status: impl Into<RecordId>) -> TaskStatusDeleteBuilder<&'c Client<T, M>> {
        TaskStatusDelete::by(self.client, status)
    }
}
