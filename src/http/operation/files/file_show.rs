//! `file_show`: one file.

use crate::{
    http::operation::files::files_of_ckan,
    model::{File, RecordId},
};

operation! {
    /// Shows what the site knows about a file, without its content.
    ///
    /// Calls the `file_show` action, available from CKAN 2.12. It's open to the file's owner, to sysadmins, and to
    /// anyone who may see the record that owns the file. For the content there's
    /// [`FileDownload`](crate::http::download::FileDownload).
    ///
    /// ```
    /// use ckan::http::operation::FileShow;
    ///
    /// let show = FileShow::builder("226056e2-6f83-47c5-8bd2-102e2b82ab9a").build();
    /// # let _ = show;
    /// ```
    FileShow, FileShowBuilder: "file_show" -> File;
    start {
        /// The file.
        id: RecordId,
    }
    requirement |_call| files_of_ckan();
}
