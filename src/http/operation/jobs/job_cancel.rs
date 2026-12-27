//! `job_cancel`: cancelling a background job.

use crate::model::JobId;

operation! {
    /// Takes a background job out of its queue and deletes it.
    ///
    /// Calls the `job_cancel` action, which only a sysadmin may use. It also succeeds for a job that a worker finished
    /// a short time ago, so a success doesn't tell you that the job didn't run. For any other job that isn't waiting,
    /// the call fails with a `NotFound` error.
    ///
    /// ```
    /// use ckan::http::operation::JobCancel;
    ///
    /// let cancel = JobCancel::builder("4c63d8cf-573b-4f64-8fb4-a8eb7ca4d778").build();
    /// # let _ = cancel;
    /// ```
    JobCancel, JobCancelBuilder: "job_cancel" -> ();
    start {
        /// The job.
        id: JobId,
    }
}
