//! `job_list`: the ids of the background jobs that are waiting.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::{CkanVersion, JobId, List, QueueName},
};

operation! {
    /// Lists the ids of the background jobs waiting in the queues, queue by queue, with the next one first.
    ///
    /// Calls the `job_list` action with `ids_only`, which only a sysadmin may do. Needs CKAN 2.12: an older site
    /// ignores the argument and returns whole jobs. [`JobList`](crate::http::operation::JobList) works on every
    /// release.
    ///
    /// A site returns at most 200 ids when you don't set a `limit`, unless it's configured differently, and doesn't
    /// tell you when there are more.
    ///
    /// ```
    /// use ckan::http::operation::JobListIds;
    ///
    /// let list = JobListIds::builder().limit(1000).build();
    /// # let _ = list;
    /// ```
    JobListIds, JobListIdsBuilder: "job_list" -> Vec<JobId>;
    constant {
        /// Asks for the ids only.
        ids_only: bool = true,
    }
    optional {
        /// Only jobs in these queues. An empty list means no condition: you get the jobs of every queue. A queue that
        /// doesn't exist has no jobs, and isn't an error.
        #[builder(into)]
        queues: List<QueueName>,
        /// The most ids to return, from all queues together.
        #[since(2, 12, Misreads)]
        limit: u32,
    }
    requirement |_list| Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads).of_argument("ids_only");
}
