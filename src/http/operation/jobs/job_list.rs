//! `job_list`: the background jobs that are waiting.

use crate::model::{Job, List, QueueName};

operation! {
    /// Lists the background jobs waiting in the queues, queue by queue, with the next one first.
    ///
    /// Calls the `job_list` action, which only a sysadmin may use. Finished jobs aren't in the list.
    ///
    /// From CKAN 2.12 on, a site returns at most 200 jobs when you don't set a `limit`, unless it's configured
    /// differently, and doesn't tell you when there are more. An older site returns all of them.
    ///
    /// ```
    /// use ckan::http::operation::JobList;
    ///
    /// let list = JobList::builder().queues(["default"]).build();
    /// # let _ = list;
    /// ```
    JobList, JobListBuilder: "job_list" -> Vec<Job>;
    optional {
        /// Only jobs in these queues. An empty list means no condition: you get the jobs of every queue. A queue that
        /// doesn't exist has no jobs, and isn't an error.
        #[builder(into)]
        queues: List<QueueName>,
        /// The most jobs to return, from all queues together. Needs CKAN 2.12: an older site silently ignores this and
        /// returns every job.
        #[since(2, 12, Misreads)]
        limit: u32,
    }
}
