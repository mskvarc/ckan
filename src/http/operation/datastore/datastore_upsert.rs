//! `datastore_upsert`: records that are added or changed.

use crate::{
    http::operation::datastore::{counting, datastore},
    model::{List, Record, RecordCount, RecordId, UpsertMethod, UpsertedRecords},
};

operation! {
    /// Adds records to a table, or changes the ones that are already there.
    ///
    /// Calls the `datastore_upsert` action. You need to be allowed to change the resource. Unless you set another
    /// `method`, a record whose key is already in the table changes the fields that the record has, and any other
    /// record is added. That needs a table with a primary key, or records with their `_id`. If CKAN refuses one record,
    /// it doesn't write any of them.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::DatastoreUpsert,
    ///     model::{Record, UpsertMethod},
    /// };
    ///
    /// let readings = [("East", 21.5), ("West", 18.0)]
    ///     .map(|(station, no2)| Record::default().with("station", station).with("NO2", no2));
    /// let insert = DatastoreUpsert::builder("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4", readings)
    ///     .method(UpsertMethod::Insert)
    ///     .build();
    /// # let _ = insert;
    /// ```
    DatastoreUpsert, DatastoreUpsertBuilder: "datastore_upsert" -> UpsertedRecords;
    start {
        /// The resource the table belongs to.
        resource_id: RecordId,
        /// The records. They can only have fields that the table has. Without any records, the call changes nothing.
        records: List<Record>,
    }
    optional {
        /// What happens to a record whose key is in the table, and to one whose key isn't.
        method: UpsertMethod,
        /// Returns the records as they stand in the table afterwards. Needs CKAN 2.12: an older site always returns
        /// them as they were sent.
        ///
        /// If the table has a field of type `time`, `interval` or `uuid`, CKAN 2.12.2 writes the records and then
        /// answers with a page and status 500.
        #[since(2, 12, Misreads)]
        #[builder(with = || true)]
        include_records: bool,
        /// When the site counts the table's records.
        calculate_record_count: RecordCount,
        /// Checks the records without writing any of them.
        #[builder(with = || true)]
        dry_run: bool,
        /// Also changes the table of a resource that has a file or an address. CKAN refuses that by default, because
        /// such a table is made from the file, and your change is lost the next time it's loaded.
        #[builder(with = || true)]
        force: bool,
    }
    requirement |call| datastore().and(counting(call.calculate_record_count));
}
