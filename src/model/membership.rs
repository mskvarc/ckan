//! What belongs to a group.

use crate::model::{Capacity, RecordId, State};
use serde::{Deserialize, Serialize};

/// The kind of record that belongs to a group.
///
/// The enum is `#[non_exhaustive]` because a plugin can add its own kinds of record, which end up in
/// [`Other`](Self::Other).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum MemberType {
    /// A user.
    User,
    /// A dataset, which CKAN calls a package here.
    Package,
    /// Another group, which is a parent of this one.
    Group,
    /// Any other kind, as the site names it.
    #[serde(untagged)]
    Other(String),
}

/// One record's membership in a group or an organization.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Membership {
    /// The id of the membership.
    pub id: RecordId,
    /// The group or the organization.
    pub group_id: RecordId,
    /// The kind of record that belongs to it.
    pub table_name: MemberType,
    /// The record that belongs to it.
    pub table_id: RecordId,
    /// What the record is within the group or the organization.
    pub capacity: Capacity,
    /// The state of the membership.
    pub state: State,
}

/// A record that belongs to a group, as `member_list` returns it.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "(RecordId, MemberType, String)", into = "(RecordId, MemberType, String)")]
#[non_exhaustive]
pub struct MemberRow {
    /// The record.
    pub id: RecordId,
    /// The kind of record.
    pub object_type: MemberType,
    /// What the record is in the group, in the site's own words: sites translate the names of the roles, so you'll see
    /// `Admin` or `Administrateur` here, not `admin`. To find the members with a certain role, ask `member_list` for
    /// that role.
    pub role: String,
}

// CKAN writes a member as a tuple, and no derive can take one apart.
impl From<(RecordId, MemberType, String)> for MemberRow {
    fn from((id, object_type, role): (RecordId, MemberType, String)) -> MemberRow {
        MemberRow { id, object_type, role }
    }
}

// CKAN writes a member as a tuple, and no derive can make one.
impl From<MemberRow> for (RecordId, MemberType, String) {
    fn from(row: MemberRow) -> (RecordId, MemberType, String) {
        (row.id, row.object_type, row.role)
    }
}

/// A role a user can have in a group or an organization.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MemberRole {
    /// The name to show, in the site's language.
    pub text: String,
    /// The role.
    pub value: Capacity,
}
