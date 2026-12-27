//! `job_clear`: clearing one queue of background jobs.

use crate::model::QueueName;
use serde::Serializer;

operation! {
    /// Deletes every background job waiting in one queue. A running job carries on.
    ///
    /// Calls the `job_clear` action, which only a sysadmin may use. If you don't name a queue, CKAN clears all of them,
    /// so that's a separate call, [`JobClearAll`](crate::http::operation::JobClearAll).
    ///
    /// The result has the queue's name. CKAN returns it even when there's no such queue, so it doesn't tell you that
    /// the name was right.
    ///
    /// ```
    /// use ckan::http::operation::JobClear;
    ///
    /// let clear = JobClear::builder("default").build();
    /// # let _ = clear;
    /// ```
    JobClear, JobClearBuilder: "job_clear" -> Vec<QueueName>;
    start {
        /// The queue.
        #[serde(rename = "queues", serialize_with = "alone")]
        queue: QueueName,
    }
}

/// Writes a queue as a list of one.
fn alone<S: Serializer>(queue: &QueueName, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_seq([queue])
}
