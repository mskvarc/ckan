//! The resource that a new table belongs to.

use crate::model::{DatasetRef, OtherFields, ResourceFormat};
use serde::Serialize;

/// The resource that CKAN creates for a new table.
///
/// This isn't a [`ResourceDraft`](crate::model::ResourceDraft): the resource's data is the table, so it has no address,
/// no file and no checksum. A resource with an address would be handed to the `DataPusher` and get no table.
///
/// ```
/// use ckan::model::TableResourceDraft;
///
/// let resource = TableResourceDraft::builder("air-quality-2025")
///     .name("Readings")
///     .build();
/// assert_eq!(
///     serde_json::to_string(&resource)?,
///     r#"{"package_id":"air-quality-2025","name":"Readings"}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, bon::Builder)]
#[non_exhaustive]
pub struct TableResourceDraft {
    /// The dataset.
    #[builder(start_fn, into)]
    package_id: DatasetRef,
    /// The name.
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    /// The description, in Markdown.
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    /// The format.
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    format: Option<ResourceFormat>,
    /// Fields defined by a plugin of the site. CKAN silently drops any that no plugin defines.
    #[builder(default)]
    #[serde(flatten)]
    other: OtherFields,
}
