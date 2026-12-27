//! `file_owner_scan`: a record's files.

use crate::{
    http::operation::files::files_of_ckan,
    model::{FileOrder, FileOwner, FoundFiles, List},
};

operation! {
    /// Lists the files that belong to a record.
    ///
    /// Calls the `file_owner_scan` action, available from CKAN 2.12. You need to be allowed to change the record. CKAN
    /// warns that a later release may change or remove this action.
    ///
    /// If you give the owner by its name, CKAN finds nothing and doesn't report an error.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::FileOwnerScan,
    ///     model::{FileField, FileOrder, FileOwner},
    /// };
    ///
    /// let dataset = FileOwner::dataset("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4");
    /// let scan = FileOwnerScan::builder(dataset)
    ///     .sort([FileOrder::descending(FileField::Created)])
    ///     .rows(50)
    ///     .build();
    /// # let _ = scan;
    /// ```
    FileOwnerScan, FileOwnerScanBuilder: "file_owner_scan" -> FoundFiles;
    start {
        /// The record.
        #[serde(flatten)]
        owner: FileOwner,
    }
    optional {
        /// How many files to skip at the start.
        start: u32,
        /// The most files to return, 10 by default.
        rows: u32,
        /// The order. By default it's by name. Files can share a name, so one may show up on two pages and another on
        /// none. Only the storage and the location together are unique to a file.
        #[builder(into)]
        sort: List<FileOrder>,
    }
    requirement |_call| files_of_ckan();
}
