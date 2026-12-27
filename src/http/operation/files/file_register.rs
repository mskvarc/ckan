//! `file_register`: a file that's already in a storage.

use crate::{
    http::operation::files::files_of_ckan,
    model::{File, FileLocation, StorageName},
};

operation! {
    /// Tells the site about a file that something else has put into one of its storages.
    ///
    /// Calls the `file_register` action, available from CKAN 2.12. Only a sysadmin may use it. At first the file
    /// belongs to you.
    ///
    /// ```
    /// use ckan::http::operation::FileRegister;
    ///
    /// let register = FileRegister::builder("2025/readings.csv").storage("archive").build();
    /// # let _ = register;
    /// ```
    FileRegister, FileRegisterBuilder: "file_register" -> File;
    start {
        /// Where the file is in the storage.
        location: FileLocation,
    }
    optional {
        /// The storage. Without it, the site uses its default one.
        #[builder(into)]
        storage: StorageName,
    }
    requirement |_call| files_of_ckan();
}
