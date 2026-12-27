//! `datapusher_status`: what became of loading a file into a table.

use crate::{
    http::operation::datapusher::datapusher,
    model::{DatapusherJob, RecordId},
};

operation! {
    /// Shows what became of the last `DataPusher` job for a resource.
    ///
    /// Such a job loads the resource's file into a table. Calls the `datapusher_status` action. You need to be allowed
    /// to change the resource. If there was no job, CKAN answers with a `NotFound` error.
    ///
    /// The result has the job's key, which `Debug` doesn't show.
    ///
    /// ```
    /// use ckan::http::operation::DatapusherStatus;
    ///
    /// let status = DatapusherStatus::builder("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4").build();
    /// # let _ = status;
    /// ```
    DatapusherStatus, DatapusherStatusBuilder: "datapusher_status" -> DatapusherJob;
    start {
        /// The resource.
        resource_id: RecordId,
    }
    requirement |_call| datapusher();
}
