//! What a role allows.

use serde::Serialize;

/// Something a user's role in an organization lets them do there.
///
/// The enum is `#[non_exhaustive]` because a site can have others, which end up in [`Other`](Self::Other).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Permission {
    /// Seeing the private datasets, which every role allows.
    Read,
    /// Creating datasets, which editors and admins may do.
    CreateDataset,
    /// Changing datasets, which editors and admins may do.
    UpdateDataset,
    /// Deleting datasets, which editors and admins may do.
    DeleteDataset,
    /// Adding datasets to a group and taking them out, which every role allows.
    ManageGroup,
    /// Managing the members, which only admins may do.
    Membership,
    /// Everything, which only admins may do.
    Admin,
    /// Any other permission, as the site names it.
    #[serde(untagged)]
    Other(String),
}

#[cfg(test)]
mod tests {
    use crate::model::Permission;

    #[test]
    fn a_permission_has_the_name_ckan_gives_it() {
        for (permission, name) in [
            (Permission::Read, "read"),
            (Permission::CreateDataset, "create_dataset"),
            (Permission::UpdateDataset, "update_dataset"),
            (Permission::DeleteDataset, "delete_dataset"),
            (Permission::ManageGroup, "manage_group"),
            (Permission::Membership, "membership"),
            (Permission::Admin, "admin"),
            (Permission::Other("curate".to_owned()), "curate"),
        ] {
            assert_eq!(serde_json::to_value(&permission).unwrap(), name);
        }
    }
}
