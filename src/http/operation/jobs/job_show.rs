//! `job_show`: one background job.

use crate::model::{Job, JobId};

operation! {
    /// Shows a background job.
    ///
    /// Calls the `job_show` action, which only a sysadmin may use. It also finds a job that a worker finished a short
    /// time ago, and doesn't tell you that it's done. [`JobList`](crate::http::operation::JobList) returns only the
    /// ones that are waiting.
    ///
    /// ```
    /// use ckan::http::operation::JobShow;
    ///
    /// let show = JobShow::builder("4c63d8cf-573b-4f64-8fb4-a8eb7ca4d778").build();
    /// # let _ = show;
    /// ```
    JobShow, JobShowBuilder: "job_show" -> Job;
    start {
        /// The job.
        id: JobId,
    }
}
