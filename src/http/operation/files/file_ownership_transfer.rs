//! `file_ownership_transfer`: a new owner for a file.

use crate::{
    http::operation::files::files_of_ckan,
    model::{File, FileOwner, RecordId},
};

operation! {
    /// Gives a file to another record, which then decides who may see and change it.
    ///
    /// Calls the `file_ownership_transfer` action, available from CKAN 2.12. It's open to sysadmins, and to anyone who
    /// may change both the file and the new owner. CKAN doesn't check that the new owner exists.
    ///
    /// ```
    /// use ckan::{http::operation::FileOwnershipTransfer, model::FileOwner};
    ///
    /// let dataset = FileOwner::dataset("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4");
    /// let transfer = FileOwnershipTransfer::builder("226056e2-6f83-47c5-8bd2-102e2b82ab9a", dataset)
    ///     .pin()
    ///     .build();
    /// # let _ = transfer;
    /// ```
    FileOwnershipTransfer, FileOwnershipTransferBuilder: "file_ownership_transfer" -> File;
    start {
        /// The file.
        id: RecordId,
        /// The new owner.
        #[serde(flatten)]
        owner: FileOwner,
    }
    optional {
        /// Also gives away a file that's pinned to its owner. CKAN refuses that by default.
        #[builder(with = || true)]
        force: bool,
        /// Pins the file to its new owner. By default the file isn't pinned after the call, even if it was before.
        #[builder(with = || true)]
        pin: bool,
    }
    requirement |_call| files_of_ckan();
}
