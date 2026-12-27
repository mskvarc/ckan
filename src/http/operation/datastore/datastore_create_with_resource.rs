//! `datastore_create` with a resource: a new resource and its table.

use crate::{
    http::operation::datastore::{counting, datastore},
    model::{DataTable, FieldDraft, FieldRef, List, Record, RecordCount, TableAlias, TableIndex, TableResourceDraft, Trigger},
};

operation! {
    /// Creates a resource whose data is a table.
    ///
    /// Calls the `datastore_create` action. You need to be allowed to change the dataset. The answer has the resource's
    /// id, which is how every other call names the table. If CKAN refuses the table, the resource is still there, but
    /// without a table.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::DatastoreCreateWithResource,
    ///     model::{FieldType, Record, TableResourceDraft},
    /// };
    ///
    /// let resource = TableResourceDraft::builder("air-quality-2025")
    ///     .name("Readings")
    ///     .build();
    /// let create = DatastoreCreateWithResource::builder(&resource)
    ///     .fields([("station", FieldType::Text), ("NO2", FieldType::Numeric)])
    ///     .primary_key(["station"])
    ///     .records([Record::default().with("station", "East").with("NO2", 21.5)])
    ///     .build();
    /// # let _ = create;
    /// ```
    DatastoreCreateWithResource<'r>, DatastoreCreateWithResourceBuilder: "datastore_create" -> DataTable;
    start {
        /// The resource.
        resource: &'r TableResourceDraft,
    }
    optional {
        /// The fields, in order. CKAN adds one for every other field in the first record, and guesses its type.
        #[builder(into)]
        fields: List<FieldDraft>,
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
        /// Other names for reading the table. No other table may have one of these names.
        #[builder(into)]
        aliases: List<TableAlias>,
        /// The fields that together are different in every record, which is how `datastore_upsert` finds one.
        #[builder(into)]
        primary_key: List<FieldRef>,
        /// The indexes, which make searches faster. CKAN makes one for the primary key by itself, and fails with
        /// `Internal Server Error` if you list the same one here.
        #[builder(into)]
        indexes: List<TableIndex>,
        /// The functions to call for each record that's added or changed.
        #[builder(into)]
        triggers: List<Trigger>,
        /// When the site counts the table's records.
        calculate_record_count: RecordCount,
    }
    requirement |call| datastore().and(counting(call.calculate_record_count));
}
