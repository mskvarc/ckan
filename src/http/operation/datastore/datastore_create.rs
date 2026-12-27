//! `datastore_create`: a table for a resource, or changes to the one it has.

use crate::{
    http::operation::datastore::{counting, datastore},
    model::{DataTable, FieldDraft, FieldRef, List, Record, RecordCount, RecordId, TableAlias, TableIndex, Trigger},
};

operation! {
    /// Creates a table for an existing resource, or changes the table it has.
    ///
    /// Calls the `datastore_create` action. You need to be allowed to change the resource. To create a table together
    /// with its resource, use [`DatastoreCreateWithResource`](crate::http::operation::DatastoreCreateWithResource).
    ///
    /// Anything the call doesn't name stays as it is, so you can use it to add a field, change the data dictionary or
    /// give the table another key.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::DatastoreCreate,
    ///     model::{FieldDraft, FieldInfo},
    /// };
    ///
    /// let station = FieldDraft::builder("station")
    ///     .info(FieldInfo::builder().label("Station").build())
    ///     .build()?;
    /// let describe = DatastoreCreate::builder("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4")
    ///     .fields([station])
    ///     .indexes(["station"])
    ///     .build();
    /// # let _ = describe;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    DatastoreCreate, DatastoreCreateBuilder: "datastore_create" -> DataTable;
    start {
        /// The resource.
        resource_id: RecordId,
    }
    optional {
        /// The fields, in order. CKAN adds one for every other field in the first record, and guesses its type.
        ///
        /// A field that's already there gets a new `info` and keeps its type. CKAN 2.10 refuses a list that doesn't
        /// start with the fields that are already there, in their order.
        #[builder(into)]
        fields: List<FieldDraft>,
        /// Removes the fields that aren't in `fields`, **with everything that's in them**. Without `fields` it does
        /// nothing. Needs CKAN 2.11: an older site silently keeps the fields.
        #[since(2, 11, Misreads)]
        #[builder(with = || true)]
        delete_fields: bool,
        /// Records to add. What's in the table stays, and CKAN refuses the call if one of the keys is already there.
        #[builder(into)]
        records: List<Record>,
        /// Returns the added records as they stand in the table afterwards. Needs CKAN 2.12: an older site adds them
        /// but silently leaves them out of its answer.
        ///
        /// If the table has a field of type `time`, `interval` or `uuid`, CKAN 2.12.2 adds the records and then answers
        /// with a page and status 500.
        #[since(2, 12, Misreads)]
        #[builder(with = || true)]
        include_records: bool,
        /// Other names for reading the table. They replace the ones it has, and an empty list removes them all. No
        /// other table may have one of these names.
        #[builder(into)]
        aliases: List<TableAlias>,
        /// The fields that together are different in every record, which is how `datastore_upsert` finds one. They
        /// replace the ones the table has, and an empty list leaves it without a key.
        #[builder(into)]
        primary_key: List<FieldRef>,
        /// The indexes, which make searches faster. They replace the ones the table has, and an empty list removes them
        /// all. CKAN makes one for the primary key by itself, and fails with `Internal Server Error` if you list the
        /// same one here.
        #[builder(into)]
        indexes: List<TableIndex>,
        /// The functions to call for each record that's added or changed. They replace the ones the table has, and an
        /// empty list removes them all.
        #[builder(into)]
        triggers: List<Trigger>,
        /// When the site counts the table's records.
        calculate_record_count: RecordCount,
        /// Also changes the table of a resource that has a file or an address. CKAN refuses that by default, because
        /// such a table is made from the file, and your change is lost the next time it's loaded.
        #[builder(with = || true)]
        force: bool,
    }
    requirement |call| datastore().and(counting(call.calculate_record_count));
}
