//! `datastore_search`: the records of a table as comma-separated values.

use crate::model::{CsvRecords, FoundRecords};

search_operation! {
    /// Searches the records of a table and returns them as one comma-separated text.
    ///
    /// Calls the `datastore_search` action and takes the same arguments as
    /// [`DatastoreSearch`](crate::http::operation::DatastoreSearch). You need to be allowed to see the resource. The
    /// text has no header: the field names are in `fields`. For a whole table there's
    /// [`DatastoreDump`](crate::http::download::DatastoreDump).
    ///
    /// ```
    /// use ckan::http::operation::DatastoreSearchCsv;
    ///
    /// let search = DatastoreSearchCsv::builder("air_quality_2025")
    ///     .fields(["station", "NO2"])
    ///     .limit(1000)
    ///     .build();
    /// # let _ = search;
    /// ```
    ///
    /// With `full_text`, CKAN returns every field but names only the ones in `fields`, so you can't use the two
    /// together:
    ///
    /// ```compile_fail,E0277
    /// use ckan::http::operation::DatastoreSearchCsv;
    ///
    /// let search = DatastoreSearchCsv::builder("air_quality_2025")
    ///     .fields(["station", "NO2"])
    ///     .full_text("coast")
    ///     .build();
    /// ```
    DatastoreSearchCsv, DatastoreSearchCsvBuilder -> CsvRecords, Csv;
}
