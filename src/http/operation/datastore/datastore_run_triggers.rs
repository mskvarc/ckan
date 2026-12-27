//! `datastore_run_triggers`: a table's triggers, for the records that are already there.

use crate::{http::operation::datastore::datastore, model::RecordId};

operation! {
    /// Runs a table's triggers for every record in it, and returns the number of records.
    ///
    /// Calls the `datastore_run_triggers` action, which only a sysadmin may use.
    ///
    /// **Don't call it on CKAN 2.12.2.** That release returns the number of records but doesn't change any of them, and
    /// it leaves the table locked: every later call that writes to the table or drops it waits until the server gives
    /// up, and that goes on until the server is restarted. Writing every record again with `datastore_upsert` calls the
    /// triggers too.
    ///
    /// ```
    /// use ckan::http::operation::DatastoreRunTriggers;
    ///
    /// let run = DatastoreRunTriggers::builder("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4").build();
    /// # let _ = run;
    /// ```
    DatastoreRunTriggers, DatastoreRunTriggersBuilder: "datastore_run_triggers" -> u64;
    start {
        /// The resource the table belongs to.
        resource_id: RecordId,
    }
    requirement |_call| datastore();
}
