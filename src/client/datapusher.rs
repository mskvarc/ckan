//! Calls for loading files into tables.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        DatapusherStatus,
        DatapusherSubmit,
        builders::{DatapusherStatusBuilder, DatapusherSubmitBuilder},
    },
    model::RecordId,
};

/// Calls for loading files into tables with the `DataPusher`, from [`Client::datapusher`]. They need the `datapusher`
/// plugin.
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, Transport};
///
/// async fn load<T: Transport>(client: &Client<T>, resource: &str) -> Result<()> {
///     let datapusher = client.datapusher();
///     if datapusher.submit(resource).send().await? {
///         let job = datapusher.status(resource).send().await?;
///         println!("{:?} since {:?}", job.status, job.last_updated);
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Datapusher<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Datapusher<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Datapusher<'c, T, M> {
        Datapusher { client }
    }

    /// Asks for a resource's file to be loaded into its table: `datapusher_submit`. The result tells you whether a job
    /// was started.
    pub fn submit(&self, resource: impl Into<RecordId>) -> DatapusherSubmitBuilder<&'c Client<T, M>> {
        DatapusherSubmit::by(self.client, resource)
    }

    /// Shows what became of a resource's last job: `datapusher_status`.
    pub fn status(&self, resource: impl Into<RecordId>) -> DatapusherStatusBuilder<&'c Client<T, M>> {
        DatapusherStatus::by(self.client, resource)
    }
}
