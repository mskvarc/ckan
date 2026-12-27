//! A resource's file.

use crate::{
    http::download::Download,
    model::{DatasetRef, RecordId},
};

/// A resource's file.
///
/// If the file was uploaded, the site sends it itself or redirects to the storage it's in. If the resource is a link,
/// the site redirects to the resource's address.
///
/// ```
/// use ckan::http::download::{Download, ResourceDownload};
///
/// let file = ResourceDownload::new("air-quality-2025", "a1b2");
/// assert_eq!(
///     file.path(),
///     [
///         "dataset",
///         "air-quality-2025",
///         "resource",
///         "a1b2",
///         "download"
///     ]
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceDownload {
    /// The dataset the resource belongs to.
    dataset: DatasetRef,
    /// The resource.
    resource: RecordId,
}

impl ResourceDownload {
    /// The file of `resource`, which belongs to `dataset`.
    #[must_use]
    pub fn new(dataset: impl Into<DatasetRef>, resource: impl Into<RecordId>) -> ResourceDownload {
        ResourceDownload {
            dataset: dataset.into(),
            resource: resource.into(),
        }
    }
}

impl Download for ResourceDownload {
    fn path(&self) -> Vec<&str> {
        vec!["dataset", self.dataset.as_str(), "resource", self.resource.as_str(), "download"]
    }
}
