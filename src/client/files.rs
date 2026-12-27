//! Calls for working with the files a site stores.

use crate::{
    client::{Answering, Client, Downloading, ResultOnly, Transport},
    http::{
        download::FileDownload,
        operation::{
            FileCreate,
            FileDelete,
            FileOwnerScan,
            FileOwnerScanSelf,
            FileOwnershipTransfer,
            FilePin,
            FileRegister,
            FileRename,
            FileShow,
            FileUnpin,
            builders::{
                FileCreateBuilder,
                FileDeleteBuilder,
                FileOwnerScanBuilder,
                FileOwnerScanSelfBuilder,
                FileOwnershipTransferBuilder,
                FilePinBuilder,
                FileRegisterBuilder,
                FileRenameBuilder,
                FileShowBuilder,
                FileUnpinBuilder,
            },
        },
    },
    model::{FileLocation, FileOwner, RecordId},
};

/// Calls for working with the files a site stores, from [`Client::files`]. They need CKAN 2.12.
///
/// Each one is a builder that ends with `send()`.
///
/// A resource's file isn't one of these. To upload or download it, use [`Client::resources`].
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     http::Upload,
///     model::FileOwner,
/// };
///
/// async fn attach<T: Transport>(client: &Client<T>) -> Result<()> {
///     let dataset = client.datasets().show("air-quality-2025").send().await?;
///     let files = client.files();
///     let report = files
///         .create()
///         .upload(Upload::new("report.pdf", "%PDF-1.7"))
///         .send()
///         .await?;
///     files
///         .ownership_transfer(&report.id, FileOwner::dataset(dataset.id))
///         .send()
///         .await?;
///     println!(
///         "{} bytes",
///         files.download(report.id).send().await?.content.len()
///     );
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Files<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Files<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Files<'c, T, M> {
        Files { client }
    }

    /// Uploads a file to a storage: `file_create`.
    ///
    /// The builder has `send()` once `upload(..)` is set. For a large file, `send_streaming(..)` uploads it piece by
    /// piece.
    pub fn create(&self) -> FileCreateBuilder<&'c Client<T, M>> {
        FileCreate::by(self.client)
    }

    /// Registers a file that something else has put into a storage: `file_register`. Sysadmins only.
    pub fn register(&self, location: impl Into<FileLocation>) -> FileRegisterBuilder<&'c Client<T, M>> {
        FileRegister::by(self.client, location)
    }

    /// Shows what the site knows about a file: `file_show`.
    pub fn show(&self, file: impl Into<RecordId>) -> FileShowBuilder<&'c Client<T, M>> {
        FileShow::by(self.client, file)
    }

    /// Changes the name a file is shown under: `file_rename`.
    pub fn rename(&self, file: impl Into<RecordId>, name: impl Into<String>) -> FileRenameBuilder<&'c Client<T, M>> {
        FileRename::by(self.client, file, name)
    }

    /// Pins a file to its owner: `file_pin`.
    pub fn pin(&self, file: impl Into<RecordId>) -> FilePinBuilder<&'c Client<T, M>> {
        FilePin::by(self.client, file)
    }

    /// Unpins a file from its owner: `file_unpin`.
    pub fn unpin(&self, file: impl Into<RecordId>) -> FileUnpinBuilder<&'c Client<T, M>> {
        FileUnpin::by(self.client, file)
    }

    /// Gives a file to another record: `file_ownership_transfer`.
    ///
    /// CKAN doesn't check that the record exists, and silently takes a name for an id.
    pub fn ownership_transfer(&self, file: impl Into<RecordId>, owner: impl Into<FileOwner>) -> FileOwnershipTransferBuilder<&'c Client<T, M>> {
        FileOwnershipTransfer::by(self.client, file, owner)
    }

    /// Lists the files that belong to a record: `file_owner_scan`.
    pub fn owner_scan(&self, owner: impl Into<FileOwner>) -> FileOwnerScanBuilder<&'c Client<T, M>> {
        FileOwnerScan::by(self.client, owner)
    }

    /// Lists the files that belong to you: `file_owner_scan` without an owner.
    pub fn owner_scan_self(&self) -> FileOwnerScanSelfBuilder<&'c Client<T, M>> {
        FileOwnerScanSelf::by(self.client)
    }

    /// Deletes a file for good, from its storage as well: `file_delete`.
    pub fn delete(&self, file: impl Into<RecordId>) -> FileDeleteBuilder<&'c Client<T, M>> {
        FileDelete::by(self.client, file)
    }
}

impl<'c, T: Transport, M: Answering> Files<'c, T, M> {
    /// Downloads a file's content. It ends with `send()`, which returns the whole file, or `stream()`, which returns it
    /// piece by piece.
    ///
    /// If the file isn't there, or you may not see it, you get
    /// [`ResponseError::NoFile`](crate::http::ResponseError::NoFile) with status 404.
    pub fn download(&self, file: impl Into<RecordId>) -> Downloading<'c, T, FileDownload, M> {
        self.client.download(FileDownload::new(file))
    }
}
