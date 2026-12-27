//! `file_owner_scan`: your own files.

use crate::{
    http::operation::files::files_of_ckan,
    model::{FileOrder, FoundFiles, List},
};

operation! {
    /// Lists the files of the user your token belongs to.
    ///
    /// Calls the `file_owner_scan` action without an owner, available from CKAN 2.12 and open to any user. A file that
    /// was given to another record isn't in the list. CKAN warns that a later release may change or remove this action.
    ///
    /// ```
    /// use ckan::http::operation::FileOwnerScanSelf;
    ///
    /// let scan = FileOwnerScanSelf::builder().rows(50).build();
    /// # let _ = scan;
    /// ```
    FileOwnerScanSelf, FileOwnerScanSelfBuilder: "file_owner_scan" -> FoundFiles;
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
