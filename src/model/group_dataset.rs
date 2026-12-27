//! A dataset of a group, as a client writes it.

use crate::model::DatasetRef;
use serde::Serialize;

/// A dataset of a group as a client writes it, by id or name.
///
/// ```
/// use ckan::model::GroupDataset;
///
/// let dataset = GroupDataset::from("air-quality-2025");
/// assert_eq!(
///     serde_json::to_string(&dataset)?,
///     r#"{"id":"air-quality-2025"}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct GroupDataset {
    /// The dataset. CKAN takes a name in this field too, but refuses one in `name`, which is the field it documents.
    id: DatasetRef,
}

// There's no derive for this: anything that names a dataset also names a dataset of a group.
impl<D: Into<DatasetRef>> From<D> for GroupDataset {
    fn from(dataset: D) -> GroupDataset {
        GroupDataset { id: dataset.into() }
    }
}
