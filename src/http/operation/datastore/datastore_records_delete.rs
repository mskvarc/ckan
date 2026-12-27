//! `datastore_records_delete`: deleting some of a table's records.

use crate::{
    http::{
        operation::datastore::{counting, records_delete},
        table_filter::{dollar_names, needed},
    },
    model::{DeletedRecords, RecordCount, RecordId},
    query::filter::Filter,
};

operation! {
    /// Deletes the records that match a filter, with an action that never drops the table.
    ///
    /// Calls the `datastore_records_delete` action, available from CKAN 2.11. You need to be allowed to change the
    /// resource. [`DatastoreDelete`](crate::http::operation::DatastoreDelete) does the same on every release. With an
    /// empty filter, CKAN deletes every record. That's why deleting them all is a separate call,
    /// [`DatastoreRecordsDeleteAll`](crate::http::operation::DatastoreRecordsDeleteAll), and why a [`Filter`] is never
    /// empty: one made from an empty list deletes nothing.
    ///
    /// ```
    /// use ckan::{http::operation::DatastoreRecordsDelete, query::filter::field};
    ///
    /// let delete = DatastoreRecordsDelete::builder(
    ///     "1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4",
    ///     field("station").any_of(["East", "West"]),
    /// )
    /// .build();
    /// # let _ = delete;
    /// ```
    DatastoreRecordsDelete, DatastoreRecordsDeleteBuilder: "datastore_records_delete" -> DeletedRecords;
    start {
        /// The resource the table belongs to.
        resource_id: RecordId,
        /// The records to delete. Some filters need CKAN 2.12, as [`query::filter`](crate::query::filter) explains.
        filters: Filter,
    }
    optional {
        /// Returns the deleted records. Needs CKAN 2.12: an older site deletes them but silently leaves them out of its
        /// answer.
        ///
        /// If the table has a field of type `time`, `interval` or `uuid`, CKAN 2.12.2 deletes the records and then
        /// answers with a page and status 500.
        #[since(2, 12, Misreads)]
        #[builder(with = || true)]
        include_deleted_records: bool,
        /// When the site counts the records that are left.
        calculate_record_count: RecordCount,
        /// Also changes the table of a resource that has a file or an address. CKAN refuses that by default, because
        /// such a table is made from the file, and your change is lost the next time it's loaded.
        #[builder(with = || true)]
        force: bool,
    }
    requirement |call| records_delete().and(needed(call.filters.reach())).and(counting(call.calculate_record_count));
    arguments |call, site, sent| sent.with("filters", Some(call.filters.written(dollar_names(site))));
}
