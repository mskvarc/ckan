//! `file_unpin`: a file that can be given to another owner.

use crate::{
    http::operation::files::files_of_ckan,
    model::{File, RecordId},
};

operation! {
    /// Unpins a file from its owner, so it can be given to another one.
    ///
    /// Calls the `file_unpin` action, available from CKAN 2.12. It's open to the file's owner, to sysadmins, and to
    /// anyone who may change the record that owns the file. It does nothing to a file that isn't pinned.
    ///
    /// ```
    /// use ckan::http::operation::FileUnpin;
    ///
    /// let unpin = FileUnpin::builder("226056e2-6f83-47c5-8bd2-102e2b82ab9a").build();
    /// # let _ = unpin;
    /// ```
    FileUnpin, FileUnpinBuilder: "file_unpin" -> File;
    start {
        /// The file.
        id: RecordId,
    }
    requirement |_call| files_of_ckan();
}
