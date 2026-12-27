//! `file_pin`: a file that stays with its owner.

use crate::{
    http::operation::files::files_of_ckan,
    model::{File, RecordId},
};

operation! {
    /// Pins a file to its owner, so it isn't given to another one by mistake.
    ///
    /// Calls the `file_pin` action, available from CKAN 2.12. It's open to the file's owner, to sysadmins, and to
    /// anyone who may change the record that owns the file.
    ///
    /// ```
    /// use ckan::http::operation::FilePin;
    ///
    /// let pin = FilePin::builder("226056e2-6f83-47c5-8bd2-102e2b82ab9a").build();
    /// # let _ = pin;
    /// ```
    FilePin, FilePinBuilder: "file_pin" -> File;
    start {
        /// The file.
        id: RecordId,
    }
    requirement |_call| files_of_ckan();
}
