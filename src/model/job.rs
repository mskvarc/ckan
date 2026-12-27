//! Background jobs.

use crate::model::{JobId, OtherFields, QueueName};
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

/// A background job.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Job {
    /// The id.
    pub id: JobId,
    /// What the job does, in the words of the code that started it. That code doesn't have to say.
    pub title: Option<String>,
    /// When it was put in the queue, in UTC.
    pub created: DateTime,
    /// The queue.
    pub queue: QueueName,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}
