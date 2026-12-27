//! The order of records after a change.

use crate::model::{DatasetRef, RecordId};
use serde::Deserialize;

/// A dataset's resources in their new order.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[non_exhaustive]
pub struct ReorderedResources {
    /// The dataset, by the id or name you used in the call.
    pub id: DatasetRef,
    /// All of its resources, by id.
    pub order: Vec<RecordId>,
}

/// A resource's views in their new order.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[non_exhaustive]
pub struct ReorderedViews {
    /// The resource.
    pub id: RecordId,
    /// All of its views, by id.
    pub order: Vec<RecordId>,
}
