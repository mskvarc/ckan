//! `datastore_delete` without a filter: dropping a table.

use crate::{http::operation::datastore::datastore, model::RecordId};

operation! {
    /// Drops a resource's table: **all its records, its fields and its data dictionary**. The resource stays.
    ///
    /// Calls the `datastore_delete` action without a filter. You need to be allowed to change the resource. To delete
    /// only some of the records, use [`DatastoreDelete`](crate::http::operation::DatastoreDelete). To delete all of
    /// them and keep the table, use [`DatastoreRecordsDeleteAll`](crate::http::operation::DatastoreRecordsDeleteAll).
    ///
    /// ```
    /// use ckan::http::operation::DatastoreDropTable;
    ///
    /// let drop = DatastoreDropTable::builder("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4").build();
    /// # let _ = drop;
    /// ```
    DatastoreDropTable, DatastoreDropTableBuilder: "datastore_delete" -> ();
    start {
        /// The resource the table belongs to.
        resource_id: RecordId,
    }
    optional {
        /// Also changes the table of a resource that has a file or an address. CKAN refuses that by default, because
        /// such a table is made from the file, and your change is lost the next time it's loaded.
        #[builder(with = || true)]
        force: bool,
    }
    requirement |_call| datastore();
}
