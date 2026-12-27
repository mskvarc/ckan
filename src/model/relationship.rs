//! Relationships between datasets.

use crate::model::{DatasetName, null::null_as_default};
use serde::{Deserialize, Serialize};

/// How one dataset relates to another. Each type has an opposite, which is the same relationship seen from the other
/// dataset.
///
/// The enum is exhaustive: CKAN has these types, and no plugin can add one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    /// The subject depends on the object.
    DependsOn,
    /// The object depends on the subject.
    DependencyOf,
    /// The subject is derived from the object.
    DerivesFrom,
    /// The object is derived from the subject.
    HasDerivation,
    /// The subject links to the object.
    LinksTo,
    /// The object links to the subject.
    LinkedFrom,
    /// The subject is a child of the object.
    ChildOf,
    /// The subject is the parent of the object.
    ParentOf,
}

/// A relationship between two datasets.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Relationship {
    /// The dataset the relationship is described from.
    pub subject: DatasetName,
    /// How the subject relates to the object.
    #[serde(rename = "type")]
    pub relationship_type: RelationshipType,
    /// The other dataset.
    pub object: DatasetName,
    /// A comment, or an empty text.
    #[serde(default, deserialize_with = "null_as_default")]
    pub comment: String,
}
