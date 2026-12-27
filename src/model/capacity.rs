//! The part a member plays in a group.

use serde::{Deserialize, Serialize};

/// The part a member plays in a group or an organization: a user's role, or how a dataset or another group belongs to
/// it.
///
/// CKAN calls it a role when it's given to a user, and a capacity everywhere else. Collaborators on a dataset have one
/// of the same roles.
///
/// The enum is `#[non_exhaustive]` because CKAN takes any text in the places where it doesn't check the role. Such a
/// text ends up in [`Other`](Self::Other).
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Capacity {
    /// The user may do everything with the organization and its datasets, and manages its members.
    #[display("admin")]
    Admin,
    /// The user creates, edits and deletes the organization's datasets. The web interface doesn't offer this role for a
    /// group.
    #[display("editor")]
    Editor,
    /// The user sees the organization's private datasets, and adds datasets to a group.
    #[display("member")]
    Member,
    /// What a dataset or another group is in a group, and also a user who was added without a role.
    #[display("public")]
    Public,
    /// Anything else, as the site names it.
    #[display("{_0}")]
    #[serde(untagged)]
    Other(String),
}

#[cfg(test)]
mod tests {
    use crate::model::Capacity;

    #[test]
    fn a_capacity_is_read_written_and_shown_as_ckan_names_it() {
        for (capacity, name) in [
            (Capacity::Admin, "admin"),
            (Capacity::Editor, "editor"),
            (Capacity::Member, "member"),
            (Capacity::Public, "public"),
            (Capacity::Other("curator".to_owned()), "curator"),
        ] {
            assert_eq!(serde_json::to_value(&capacity).unwrap(), name);
            assert_eq!(serde_json::from_value::<Capacity>(name.into()).unwrap(), capacity);
            assert_eq!(capacity.to_string(), name);
        }
    }
}
