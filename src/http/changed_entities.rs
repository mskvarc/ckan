//! The records a call changed.

use crate::model::RecordId;
use indexmap::IndexMap;
use serde::Deserialize;

/// The records a call changed, by kind. CKAN 2.12 sends them along with the result of some actions.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(transparent)]
pub struct ChangedEntities(IndexMap<String, Vec<RecordId>>);

impl ChangedEntities {
    /// The ids of the changed records that CKAN lists under `kind`, such as `packages` for datasets.
    #[must_use]
    pub fn of(&self, kind: &str) -> &[RecordId] {
        self.0.get(kind).map_or(&[], Vec::as_slice)
    }

    /// Each kind with the ids of its changed records, in the order the site sent them.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &[RecordId])> {
        self.0.iter().map(|(kind, ids)| (kind.as_str(), ids.as_slice()))
    }
}
