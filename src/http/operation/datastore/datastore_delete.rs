//! `datastore_delete` with a filter: deleting some of a table's records.

use crate::{
    http::{
        operation::datastore::{counting, datastore},
        table_filter::{dollar_names, needed},
    },
    model::{DeletedRecords, RecordCount, RecordId},
    query::filter::Filter,
};

operation! {
    /// Deletes the records of a table that match a filter.
    ///
    /// Calls the `datastore_delete` action. You need to be allowed to change the resource. Without a filter, CKAN drops
    /// the whole table. That's why dropping it is a separate call,
    /// [`DatastoreDropTable`](crate::http::operation::DatastoreDropTable), and why a [`Filter`] is never empty: one
    /// made from an empty list deletes nothing.
    ///
    /// From CKAN 2.11 on, [`DatastoreRecordsDelete`](crate::http::operation::DatastoreRecordsDelete) does the same with
    /// an action that can't drop a table.
    ///
    /// ```
    /// use ckan::{http::operation::DatastoreDelete, query::filter::field};
    ///
    /// let delete = DatastoreDelete::builder(
    ///     "1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4",
    ///     field("station").is("East") & field("year").is(2019),
    /// )
    /// .build();
    /// # let _ = delete;
    /// ```
    ///
    /// Only a search takes a list of filters:
    ///
    /// ```compile_fail,E0277
    /// use ckan::{http::operation::DatastoreDelete, query::filter::field};
    ///
    /// let filters = [field("station").is("East"), field("year").is(2019)];
    /// let delete = DatastoreDelete::builder("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4", filters).build();
    /// ```
    DatastoreDelete, DatastoreDeleteBuilder: "datastore_delete" -> DeletedRecords;
    start {
        /// The resource the table belongs to.
        resource_id: RecordId,
        /// The records to delete. Some filters need CKAN 2.12, as [`query::filter`](crate::query::filter) explains.
        filters: Filter,
    }
    optional {
        /// Returns the deleted records. Needs CKAN 2.12.
        ///
        /// If the table has a field of type `time`, `interval` or `uuid`, CKAN 2.12.2 deletes the records and then
        /// answers with a page and status 500.
        #[since(2, 12, Refuses)]
        #[builder(with = || true)]
        include_deleted_records: bool,
        /// When the site counts the records that are left.
        calculate_record_count: RecordCount,
        /// Also changes the table of a resource that has a file or an address. CKAN refuses that by default, because
        /// such a table is made from the file, and your change is lost the next time it's loaded.
        #[builder(with = || true)]
        force: bool,
    }
    requirement |call| datastore().and(needed(call.filters.reach())).and(counting(call.calculate_record_count));
    arguments |call, site, sent| sent.with("filters", Some(call.filters.written(dollar_names(site))));
}
