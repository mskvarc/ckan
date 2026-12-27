//! Users who have a role in a single dataset.

use crate::model::{Capacity, RecordId};
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

/// A collaborator on a dataset: a user with a role in that one dataset, whatever they are in its organization.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Collaborator {
    /// The dataset.
    pub package_id: RecordId,
    /// The user.
    pub user_id: RecordId,
    /// The role.
    pub capacity: Capacity,
    /// When the role was given or last changed.
    pub modified: DateTime,
}

/// A dataset that a user collaborates on, and in which role.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Collaboration {
    /// The dataset.
    pub package_id: RecordId,
    /// The user's role.
    pub capacity: Capacity,
    /// When the role was given or last changed.
    pub modified: DateTime,
}
