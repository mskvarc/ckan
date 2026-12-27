//! `datastore_search`: the records of a table.

use crate::model::{FoundRecords, Record};

search_operation! {
    /// Searches the records of a table.
    ///
    /// Calls the `datastore_search` action. You need to be allowed to see the resource. Without arguments you get the
    /// first 100 records. From a client's handle, the builder also has `pages()`, which returns all of them, sorted by
    /// `_id`, or by your `sort` and then by `_id`. There's no `pages()` together with `distinct`.
    ///
    /// CKAN gets the records wrong if one of the table's fields has a certain name: `j` on 2.10 and 2.11, and
    /// `select_cols` on 2.12. The records then have only the value of that field. For such a table, use
    /// [`DatastoreSearchLists`](crate::http::operation::DatastoreSearchLists).
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::DatastoreSearch,
    ///     query::{filter::field, sort::Order},
    /// };
    ///
    /// let search = DatastoreSearch::builder("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4")
    ///     .filters(field("station").any_of(["East", "West"]))
    ///     .fields(["station", "measured", "NO2"])
    ///     .sort([Order::descending("measured")])
    ///     .limit(50)
    ///     .build();
    /// # let _ = search;
    /// ```
    DatastoreSearch, DatastoreSearchBuilder -> Vec<Record>;
}

search_pages!(DatastoreSearch, DatastoreSearchBuilder, Record);
