//! `file_rename`: another name for a file.

use crate::{
    http::operation::files::files_of_ckan,
    model::{File, RecordId},
};

operation! {
    /// Gives a file another name to show, and leaves it where it is in its storage.
    ///
    /// Calls the `file_rename` action, available from CKAN 2.12. It's open to the file's owner, to sysadmins, and to
    /// anyone who may change the record that owns the file.
    ///
    /// ```
    /// use ckan::http::operation::FileRename;
    ///
    /// let rename = FileRename::builder("226056e2-6f83-47c5-8bd2-102e2b82ab9a", "annual-report-2025.pdf").build();
    /// # let _ = rename;
    /// ```
    FileRename, FileRenameBuilder: "file_rename" -> File;
    start {
        /// The file.
        id: RecordId,
        /// The new name, which several files can have. CKAN changes it the way `file_create` does.
        name: String,
    }
    requirement |_call| files_of_ckan();
}
