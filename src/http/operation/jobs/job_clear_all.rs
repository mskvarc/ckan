//! `job_clear`: clearing every queue of background jobs.

use crate::model::QueueName;

operation! {
    /// Deletes every background job waiting in any of the site's queues. A running job carries on.
    ///
    /// Calls the `job_clear` action without a queue, which only a sysadmin may do.
    /// [`JobClear`](crate::http::operation::JobClear) clears a single queue. The result has the names of the queues.
    ///
    /// ```
    /// use ckan::http::operation::JobClearAll;
    ///
    /// let clear = JobClearAll::builder().build();
    /// # let _ = clear;
    /// ```
    JobClearAll, JobClearAllBuilder: "job_clear" -> Vec<QueueName>;
}
