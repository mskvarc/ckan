//! Calls for working with background jobs.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        JobCancel,
        JobClear,
        JobClearAll,
        JobList,
        JobListIds,
        JobShow,
        builders::{JobCancelBuilder, JobClearAllBuilder, JobClearBuilder, JobListBuilder, JobListIdsBuilder, JobShowBuilder},
    },
    model::{JobId, QueueName},
};

/// Calls for working with background jobs, from [`Client::jobs`]. Sysadmins only.
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, Transport};
///
/// async fn print<T: Transport>(client: &Client<T>) -> Result<()> {
///     for job in client.jobs().list().queues(["default"]).send().await? {
///         println!("{}: {}", job.created, job.title.unwrap_or_default());
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Jobs<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Jobs<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Jobs<'c, T, M> {
        Jobs { client }
    }

    /// Lists the jobs waiting in the queues: `job_list`.
    ///
    /// Without a limit, CKAN 2.12 returns at most 200 jobs and doesn't tell you when there are more.
    pub fn list(&self) -> JobListBuilder<&'c Client<T, M>> {
        JobList::by(self.client)
    }

    /// Lists the ids of the jobs waiting in the queues: `job_list` with `ids_only`. Needs CKAN 2.12.
    pub fn list_ids(&self) -> JobListIdsBuilder<&'c Client<T, M>> {
        JobListIds::by(self.client)
    }

    /// Shows a job: `job_show`. It also finds one that finished a short time ago.
    pub fn show(&self, job: impl Into<JobId>) -> JobShowBuilder<&'c Client<T, M>> {
        JobShow::by(self.client, job)
    }

    /// Takes a job out of its queue and deletes it: `job_cancel`.
    pub fn cancel(&self, job: impl Into<JobId>) -> JobCancelBuilder<&'c Client<T, M>> {
        JobCancel::by(self.client, job)
    }

    /// Deletes every job waiting in one queue: `job_clear`.
    pub fn clear(&self, queue: impl Into<QueueName>) -> JobClearBuilder<&'c Client<T, M>> {
        JobClear::by(self.client, queue)
    }

    /// Deletes every job waiting in any queue: `job_clear` without a queue.
    pub fn clear_all(&self) -> JobClearAllBuilder<&'c Client<T, M>> {
        JobClearAll::by(self.client)
    }
}
