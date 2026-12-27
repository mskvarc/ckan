//! What became of a task.

use crate::model::{EntityType, OtherFields, RecordId, TaskKey, TaskState, TaskType};
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

/// What became of a task on a record, as written down by the program that did it. The `DataPusher` keeps the state of
/// its jobs this way.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaskStatus {
    /// The id.
    pub id: RecordId,
    /// The record the task was about.
    pub entity_id: RecordId,
    /// What kind of record that is.
    pub entity_type: EntityType,
    /// The kind of task.
    pub task_type: TaskType,
    /// What tells this status apart from others for the same task on the same record.
    pub key: TaskKey,
    /// What the program wrote, in its own format. The `DataPusher` writes JSON with the id and the key of its job.
    pub value: String,
    /// The state of the task.
    pub state: Option<TaskState>,
    /// What went wrong, in the program's own format.
    pub error: Option<String>,
    /// The time the program gave or, if it gave none, the time of the first call, in the server's time zone. An update
    /// without a time doesn't change it. It's `None` when something other than CKAN wrote the status.
    pub last_updated: Option<DateTime>,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// The task statuses that a call wrote.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdatedTaskStatuses {
    /// The statuses, in the order of the call.
    pub results: Vec<TaskStatus>,
}

/// A task status as you send it.
///
/// A site has one status for each combination of record, kind of task and key. A call changes the status if it's
/// already there, and creates it otherwise. It doesn't touch the state, the error or the time if you leave them out,
/// **not even the time**: without `last_updated`, a status goes on saying when it was first written.
///
/// ```
/// use ckan::model::TaskStatusDraft;
/// use jiff::civil::date;
///
/// let done = TaskStatusDraft::builder()
///     .entity_id("a1b2")
///     .entity_type("resource")
///     .task_type("link-check")
///     .key("nightly")
///     .value("200")
///     .state("complete")
///     .last_updated(date(2025, 1, 2).at(3, 4, 5, 0))
///     .build();
/// assert_eq!(
///     serde_json::to_value(&done)?["last_updated"],
///     "2025-01-02T03:04:05"
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, bon::Builder)]
#[non_exhaustive]
pub struct TaskStatusDraft {
    /// The id of the status you mean. CKAN then changes that one, whatever its record, kind and key were, and answers
    /// with a `NotFound` error if it isn't there.
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<RecordId>,
    /// The record the task is about. CKAN doesn't check that it exists.
    #[builder(into)]
    entity_id: RecordId,
    /// What kind of record that is.
    #[builder(into)]
    entity_type: EntityType,
    /// The kind of task.
    #[builder(into)]
    task_type: TaskType,
    /// What tells this status apart from others for the same task on the same record.
    #[builder(into)]
    key: TaskKey,
    /// Any text. CKAN documents it as optional, but fails with an `Internal` error when a new status has none.
    #[builder(into)]
    value: String,
    /// The state of the task.
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    state: Option<TaskState>,
    /// What went wrong. An empty text removes the error that's there.
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    /// When the status was written. The programs that come with CKAN write UTC. If you leave it out, a new status gets
    /// the time of the call, in the server's time zone, and an existing one keeps its time.
    #[serde(skip_serializing_if = "Option::is_none")]
    last_updated: Option<DateTime>,
}
