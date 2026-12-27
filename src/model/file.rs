//! Files that a site stores.

use crate::model::{FileHash, FileLocation, FileOwnerType, HashAlgorithm, MediaTypeText, OtherFields, RecordId, StorageName};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// A file that a site keeps in one of its storages. The content isn't in here: you get that with a download.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct File {
    /// The id.
    pub id: RecordId,
    /// The name to show, which a download has too. It may not be the one you gave: CKAN writes it in lowercase, with
    /// `-` instead of a space, and drops anything that isn't a letter, a digit, `.`, `_` or `-`. Several files can have
    /// the same name.
    pub name: String,
    /// Where the file is in its storage. There's at most one file in each place.
    pub location: FileLocation,
    /// The storage.
    pub storage: StorageName,
    /// The media type, which the storage usually works out from the content.
    pub content_type: MediaTypeText,
    /// The size in bytes.
    pub size: u64,
    /// The checksum, or an empty text if the storage has none.
    pub hash: FileHash,
    /// How the checksum was computed, or an empty text.
    pub algorithm: HashAlgorithm,
    /// When the file was registered with the site.
    pub created: Timestamp,
    /// What the storage keeps with the file.
    pub storage_data: OtherFields,
    /// The kind of record that owns the file, or `None` if no record does.
    pub owner_type: Option<FileOwnerType>,
    /// The record that owns the file, or `None` if no record does.
    pub owner_id: Option<RecordId>,
    /// Whether the file is pinned to its owner, so that it isn't given to another by mistake.
    pub pinned: bool,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// The files a call found.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FoundFiles {
    /// How many files there are across all pages.
    pub count: u64,
    /// The files on this page.
    pub results: Vec<File>,
}
