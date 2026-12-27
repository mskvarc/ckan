//! `datastore_records_delete` with an empty filter: deleting every record of a table.

use crate::{
    http::operation::datastore::{counting, records_delete},
    model::{RecordCount, RecordId},
};
use serde::Serialize;

/// The filter CKAN reads as every record: an object without a condition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct EveryRecord {}

operation! {
    /// Deletes **every record** of a table, but keeps the table.
    ///
    /// The fields, the data dictionary and the aliases stay. Calls the `datastore_records_delete` action with an empty
    /// filter, available from CKAN 2.11. You need to be allowed to change the resource. The next record you add gets a
    /// number that carries on from the deleted ones.
    ///
    /// An older site has no call that empties a table and leaves everything else as it was. On such a site,
    /// `datastore_delete` with an empty filter also marks the resource as one without a table.
    ///
    /// ```
    /// use ckan::http::operation::DatastoreRecordsDeleteAll;
    ///
    /// let delete = DatastoreRecordsDeleteAll::builder("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4").build();
    /// # let _ = delete;
    /// ```
    DatastoreRecordsDeleteAll, DatastoreRecordsDeleteAllBuilder: "datastore_records_delete" -> ();
    start {
        /// The resource the table belongs to.
        resource_id: RecordId,
    }
    constant {
        /// No condition, so every record matches.
        filters: EveryRecord = EveryRecord {},
    }
    optional {
        /// When the site counts the records that are left.
        calculate_record_count: RecordCount,
        /// Also changes the table of a resource that has a file or an address. CKAN refuses that by default, because
        /// such a table is made from the file, and your change is lost the next time it's loaded.
        #[builder(with = || true)]
        force: bool,
    }
    requirement |call| records_delete().and(counting(call.calculate_record_count));
}
