//! `file_delete`: deleting a file for good.

use crate::{
    http::operation::files::files_of_ckan,
    model::{File, RecordId},
};

operation! {
    /// Deletes a file for good, from its storage too, and returns what the site knew about it.
    ///
    /// Calls the `file_delete` action, available from CKAN 2.12. It's open to the file's owner, to sysadmins, and to
    /// anyone who may delete the record that owns the file. It deletes a pinned file too.
    ///
    /// ```
    /// use ckan::http::operation::FileDelete;
    ///
    /// let delete = FileDelete::builder("226056e2-6f83-47c5-8bd2-102e2b82ab9a").build();
    /// # let _ = delete;
    /// ```
    FileDelete, FileDeleteBuilder: "file_delete" -> File;
    start {
        /// The file.
        id: RecordId,
    }
    requirement |_call| files_of_ckan();
}
