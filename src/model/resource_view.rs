//! A view of a resource.

use crate::model::{OtherFields, RecordId, ViewType};
use serde::{Deserialize, Serialize};

/// A view of a resource: how the web interface shows its data.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ResourceView {
    /// The id.
    pub id: RecordId,
    /// The resource.
    pub resource_id: RecordId,
    /// The dataset the resource belongs to.
    pub package_id: RecordId,
    /// The title.
    pub title: Option<String>,
    /// The description, in Markdown.
    pub description: Option<String>,
    /// The type.
    pub view_type: ViewType,
    /// The view's configuration, as its type defines it. CKAN writes it next to the other fields.
    #[serde(flatten)]
    pub config: OtherFields,
}
