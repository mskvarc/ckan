//! `file_create`: a new file in a storage.

use crate::{
    http::operation::files::files_of_ckan,
    model::{File, StorageName},
};

operation! {
    /// Uploads a file to one of the site's storages.
    ///
    /// Calls the `file_create` action, available from CKAN 2.12. Only a sysadmin may use it, unless the site is
    /// configured differently. At first the file belongs to you. A resource's file isn't uploaded this way: use
    /// `resource_create` for that.
    ///
    /// Once the file is set, the builder has `build()` and `send()`. For a large file, `send_streaming()` uploads it
    /// piece by piece.
    ///
    /// ```
    /// use ckan::http::{Upload, operation::FileCreate};
    ///
    /// let create = FileCreate::builder()
    ///     .upload(Upload::new("report.pdf", "%PDF-1.7"))
    ///     .name("annual-report-2025.pdf")
    ///     .build();
    /// # let _ = create;
    /// ```
    ///
    /// A call without a file doesn't compile:
    ///
    /// ```compile_fail,E0277
    /// use ckan::http::operation::FileCreate;
    ///
    /// let create = FileCreate::builder().name("annual-report-2025.pdf").build();
    /// ```
    FileCreate, FileCreateBuilder: "file_create" -> File;
    optional {
        /// The file's name, which is the upload's name by default. CKAN writes it in lowercase, turns spaces into `-`,
        /// and drops a path in front of it and anything that isn't a letter, a digit, `.`, `_` or `-`. Unless the site
        /// is configured differently, the name is also the file's place in the storage, and CKAN refuses one that's
        /// taken.
        #[builder(into)]
        name: String,
        /// The storage. Without it, the site uses its default one.
        #[builder(into)]
        storage: StorageName,
    }
    file {
        /// The file. The storage works out its media type from the content and ignores the one that's sent.
        #[state(Upload)]
        #[required(Upload)]
        upload,
    }
    requirement |_call| files_of_ckan();
}
