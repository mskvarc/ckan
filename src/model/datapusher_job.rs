//! Jobs of the `DataPusher`.

use crate::model::{JobId, OtherFields, RawJson, TaskState};
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

secret_text! {
    /// The key to a `DataPusher` job: anyone who has it can read the job and delete it.
    ///
    /// `Debug` shows a placeholder instead of the key, and there's no `Display`.
    ///
    /// ```
    /// use ckan::model::JobKey;
    ///
    /// let key = JobKey::from("6f0cf5a4-3cd0-4a5b-9a43-4b8f5f2ad3a0");
    /// assert_eq!(format!("{key:?}"), "JobKey([redacted])");
    /// ```
    JobKey
}

/// What became of the last `DataPusher` job to load a resource's file into a table.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DatapusherJob {
    /// The job's state: `submitting`, `pending`, `complete` or `error`.
    pub status: Option<TaskState>,
    /// The job's id, or `None` if the `DataPusher` didn't take it.
    pub job_id: Option<JobId>,
    /// The job's address, made from the site's settings. In most cases only the site's own server can reach it.
    pub job_url: Option<String>,
    /// The key to the job.
    pub job_key: Option<JobKey>,
    /// When the state last changed, in UTC.
    pub last_updated: Option<DateTime>,
    /// The job as the `DataPusher` describes it, with its log. If the site can't ask the `DataPusher`, this is an
    /// object with an `error`.
    pub task_info: Option<RawJson>,
    /// What went wrong, in the format of whichever program noticed it. It's an empty object if nothing did.
    pub error: Option<RawJson>,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}
