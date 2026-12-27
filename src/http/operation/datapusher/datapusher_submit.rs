//! `datapusher_submit`: loading a file into a table.

use crate::{http::operation::datapusher::datapusher, model::RecordId};

operation! {
    /// Asks the `DataPusher` to load a resource's file into a table.
    ///
    /// The new table takes the place of the one the resource has. Calls the `datapusher_submit` action. You need to be
    /// allowed to change the resource. The result says whether a job was started. It's `false` when a job for the
    /// resource is still running, when a plugin of the site doesn't want the file, and also when there's no such
    /// resource.
    ///
    /// [`DatapusherStatus`](crate::http::operation::DatapusherStatus) shows what became of the job.
    ///
    /// ```
    /// use ckan::http::operation::DatapusherSubmit;
    ///
    /// let submit = DatapusherSubmit::builder("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4")
    ///     .ignore_hash()
    ///     .build();
    /// # let _ = submit;
    /// ```
    DatapusherSubmit, DatapusherSubmitBuilder: "datapusher_submit" -> bool;
    start {
        /// The resource.
        resource_id: RecordId,
    }
    optional {
        /// Marks the resource as one whose data is the table. **An uploaded file can't be downloaded any more** after
        /// that: the `DataPusher` 0.0.21 sets the `url_type` to `datapusher`, and the file's address then leads to
        /// itself. CKAN documents that this sets `datastore` and the address of a dump of the table, but it doesn't.
        #[builder(with = || true)]
        set_url_type: bool,
        /// Loads the file even if it's the one that was loaded last.
        #[builder(with = || true)]
        ignore_hash: bool,
    }
    requirement |_call| datapusher();
}
