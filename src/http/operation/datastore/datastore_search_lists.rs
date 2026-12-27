//! `datastore_search`: the records of a table as lists.

use crate::model::{FoundRecords, RawJson};

search_operation! {
    /// Searches the records of a table and returns their values without the field names.
    ///
    /// Calls the `datastore_search` action. You need to be allowed to see the resource. The answer has the field names
    /// only once, in `fields`, and is smaller than that of
    /// [`DatastoreSearch`](crate::http::operation::DatastoreSearch), which takes the same arguments plus `full_text`.
    /// From a client's handle, the builder also has `pages()`, which returns all records, but not together with
    /// `distinct`.
    ///
    /// To search for words with `q` here, you also need `fields`, because CKAN refuses the call without it. There's no
    /// `full_text`, because CKAN returns the wrong values for it.
    ///
    /// To use `distinct` here you also need `without_total()`, because CKAN can't count such records and refuses the
    /// call. CKAN 2.12 also refuses `distinct` together with `sort`.
    ///
    /// ```
    /// use ckan::http::operation::DatastoreSearchLists;
    ///
    /// let search = DatastoreSearchLists::builder("air_quality_2025")
    ///     .fields(["station", "NO2"])
    ///     .build();
    /// # let _ = search;
    /// ```
    DatastoreSearchLists, DatastoreSearchListsBuilder -> Vec<Vec<RawJson>>, Lists;
}

search_pages!(DatastoreSearchLists, DatastoreSearchListsBuilder, Vec<RawJson>);
