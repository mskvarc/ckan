//! Who owns a file.

use crate::model::RecordId;
use serde::{Deserialize, Serialize};

/// The kind of record that owns a file.
///
/// Anyone who may see or change such a record may do the same with its files, unless the site is configured
/// differently.
///
/// The enum is `#[non_exhaustive]` because a plugin can add its own kinds of record, which end up in
/// [`Other`](Self::Other).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum FileOwnerType {
    /// A user, who owns an uploaded file until it's given to another record.
    User,
    /// A dataset, which CKAN calls a package here.
    Package,
    /// A resource.
    Resource,
    /// A group.
    Group,
    /// An organization.
    Organization,
    /// Any other kind, as the site names it.
    #[serde(untagged)]
    Other(String),
}

/// The owner of a file: the kind of record, and its id.
///
/// CKAN doesn't check the owner. If you give a record's **name** instead of its id, the file belongs to that name, and
/// a call for the record's files doesn't find it.
///
/// ```
/// use ckan::model::{FileOwner, FileOwnerType};
///
/// let dataset = FileOwner::new(
///     FileOwnerType::Package,
///     "1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4",
/// );
/// assert_eq!(
///     serde_json::to_string(&dataset)?,
///     r#"{"owner_type":"package","owner_id":"1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4"}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct FileOwner {
    /// The kind of record.
    owner_type: FileOwnerType,
    /// The record's id.
    owner_id: RecordId,
}

impl FileOwner {
    /// Names the record of the kind `owner_type` with the id `id` as the owner.
    #[must_use]
    pub fn new(owner_type: FileOwnerType, id: impl Into<RecordId>) -> FileOwner {
        FileOwner {
            owner_type,
            owner_id: id.into(),
        }
    }

    /// Names the user with the id `id` as the owner.
    #[must_use]
    pub fn user(id: impl Into<RecordId>) -> FileOwner {
        FileOwner::new(FileOwnerType::User, id)
    }

    /// Names the dataset with the id `id` as the owner.
    #[must_use]
    pub fn dataset(id: impl Into<RecordId>) -> FileOwner {
        FileOwner::new(FileOwnerType::Package, id)
    }
}

#[cfg(test)]
mod tests {
    use crate::model::FileOwnerType;

    #[test]
    fn a_kind_of_owner_is_read_and_written_as_ckan_names_it() {
        for (kind, text) in [
            (FileOwnerType::User, r#""user""#),
            (FileOwnerType::Package, r#""package""#),
            (FileOwnerType::Resource, r#""resource""#),
            (FileOwnerType::Group, r#""group""#),
            (FileOwnerType::Organization, r#""organization""#),
            (FileOwnerType::Other("email_domain".to_owned()), r#""email_domain""#),
        ] {
            assert_eq!(serde_json::to_string(&kind).unwrap(), text);
            assert_eq!(serde_json::from_str::<FileOwnerType>(text).unwrap(), kind);
        }
    }
}
