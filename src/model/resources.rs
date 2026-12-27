//! What an update does with the resources of a dataset.

use crate::model::{List, ResourceDraft};
use serde::Serialize;

/// What an update does with the resources a dataset already has.
///
/// The enum is exhaustive: there's nothing else you can do with them.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Resources {
    /// They stay as they are. This needs CKAN 2.12, because an older site removes them instead.
    Keep,
    /// The dataset ends up with these resources and no others. One with the `id` of a resource the dataset has replaces
    /// that resource, and one without an `id` is new.
    Replace(List<ResourceDraft>),
}

impl Resources {
    /// Returns whether the resources stay as they are.
    #[must_use]
    pub const fn is_keep(&self) -> bool {
        matches!(self, Self::Keep)
    }
}

// No derive can convert everything a list can be made from.
impl<I> From<I> for Resources
where
    List<ResourceDraft>: From<I>,
{
    fn from(resources: I) -> Resources {
        Resources::Replace(resources.into())
    }
}
