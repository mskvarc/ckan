//! The content of a file that a site keeps.

use crate::{
    http::{
        download::Download,
        operation::{Requirement, SiteReaction},
    },
    model::{CkanVersion, RecordId},
};

/// The content of a file that a site keeps in one of its storages, from CKAN 2.12 on.
///
/// You need to be allowed to see the file. If you aren't, or if there's no such file, the site answers with a page and
/// status 404.
///
/// ```
/// use ckan::http::download::{Download, FileDownload};
///
/// let file = FileDownload::new("226056e2-6f83-47c5-8bd2-102e2b82ab9a");
/// assert_eq!(
///     file.path(),
///     ["file", "download", "226056e2-6f83-47c5-8bd2-102e2b82ab9a"]
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileDownload {
    /// The file.
    file: RecordId,
}

impl FileDownload {
    /// The content of the file with the id `file`.
    #[must_use]
    pub fn new(file: impl Into<RecordId>) -> FileDownload {
        FileDownload { file: file.into() }
    }
}

impl Download for FileDownload {
    fn path(&self) -> Vec<&str> {
        vec!["file", "download", self.file.as_str()]
    }

    fn requirement(&self) -> Requirement {
        Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Refuses)
    }
}
