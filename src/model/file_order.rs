//! The order of a list of files.

use serde::Serialize;

/// One step in the order of a list of files: a field, and which end of it comes first.
///
/// ```
/// use ckan::model::{FileField, FileOrder};
///
/// let latest = FileOrder::descending(FileField::Created);
/// assert_eq!(serde_json::to_string(&latest)?, r#"["created","desc"]"#);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(into = "(FileField, &'static str)")]
pub struct FileOrder {
    /// The field.
    field: FileField,
    /// Whether the largest value comes first.
    is_descending: bool,
}

/// A field you can sort files by.
///
/// No two files share both their storage and their location. Any other field can have the same value in several files.
///
/// The enum is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum FileField {
    /// The name.
    Name,
    /// The storage.
    Storage,
    /// The place in the storage.
    Location,
    /// The size.
    Size,
    /// The checksum.
    Hash,
    /// When the file was registered with the site.
    Created,
    /// Whether the file is pinned to its owner. Pinned files come last.
    Pinned,
}

impl FileOrder {
    /// Sorts by `field`, smallest value first.
    #[must_use]
    pub const fn ascending(field: FileField) -> FileOrder {
        FileOrder { field, is_descending: false }
    }

    /// Sorts by `field`, largest value first.
    #[must_use]
    pub const fn descending(field: FileField) -> FileOrder {
        FileOrder { field, is_descending: true }
    }
}

// No derive can write the direction the way CKAN names it.
impl From<FileOrder> for (FileField, &'static str) {
    fn from(order: FileOrder) -> (FileField, &'static str) {
        (order.field, if order.is_descending { "desc" } else { "asc" })
    }
}
