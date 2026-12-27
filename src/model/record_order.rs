//! The order of lists of groups and users.

use serde::Serialize;

/// The order of a list of groups or organizations.
///
/// You can sort by one field only: CKAN doesn't take a second one to break ties.
///
/// ```
/// use ckan::model::{GroupField, GroupOrder};
///
/// let order = GroupOrder::descending(GroupField::PackageCount);
/// assert_eq!(serde_json::to_string(&order)?, r#""package_count desc""#);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, derive_more::Display, Serialize)]
#[display("{field} {}", if *is_descending { "desc" } else { "asc" })]
#[serde(into = "String")]
pub struct GroupOrder {
    /// The field.
    field: GroupField,
    /// Whether the largest value comes first.
    is_descending: bool,
}

/// A field you can sort groups and organizations by.
///
/// The enum is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, derive_more::Display)]
#[non_exhaustive]
pub enum GroupField {
    /// The name, which no two of them share.
    #[display("name")]
    Name,
    /// The title.
    #[display("title")]
    Title,
    /// The number of datasets. In this order, CKAN silently **leaves out** anything that has no datasets.
    #[display("package_count")]
    PackageCount,
}

impl GroupOrder {
    /// Sorts by `field`, smallest value first.
    #[must_use]
    pub const fn ascending(field: GroupField) -> GroupOrder {
        GroupOrder { field, is_descending: false }
    }

    /// Sorts by `field`, largest value first.
    #[must_use]
    pub const fn descending(field: GroupField) -> GroupOrder {
        GroupOrder { field, is_descending: true }
    }
}

// No derive can write the field and the direction as one text.
impl From<GroupOrder> for String {
    fn from(order: GroupOrder) -> String {
        order.to_string()
    }
}

/// The field a list of users is sorted by, smallest value first.
///
/// The enum is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum UserOrder {
    /// The id.
    Id,
    /// The name.
    Name,
    /// The full name.
    Fullname,
    /// The full name, or the name for users who don't have one.
    DisplayName,
    /// When the account was created.
    Created,
    /// What the user says about themselves.
    About,
    /// Sysadmins last.
    Sysadmin,
    /// The number of public datasets the user has created. `user_list` can't sort by this when it returns only names,
    /// and fails with an `Internal` error.
    NumberCreatedPackages,
}
