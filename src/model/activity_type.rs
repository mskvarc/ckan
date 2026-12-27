//! What an activity is, and what it's about.

use serde::{Serialize, Serializer};

text_name! {
    /// What was done in an activity: a verb and the kind of record, such as `changed package`.
    ///
    /// CKAN writes `new`, `changed` or `deleted` before `package`, `group`, `organization` and `user`, and before
    /// `resource view`. Plugins can add others.
    ///
    /// ```
    /// use ckan::model::ActivityType;
    ///
    /// let changed = ActivityType::from("changed package");
    /// assert_eq!(changed.as_str(), "changed package");
    /// ```
    ActivityType
}

text_name! {
    /// A label a user needs to see an activity, such as `public`, which everyone has.
    ///
    /// While an organization's dataset is private, its label is `member-` followed by the organization's id.
    ///
    /// ```
    /// use ckan::model::PermissionLabel;
    ///
    /// let label = PermissionLabel::from("public");
    /// assert_eq!(label.as_str(), "public");
    /// ```
    PermissionLabel
}

/// The kind of record an activity keeps a copy of.
///
/// The enum is `#[non_exhaustive]` because a plugin can keep other kinds, which end up in [`Other`](Self::Other).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ActivityObjectType {
    /// A dataset.
    Dataset,
    /// A group.
    Group,
    /// An organization.
    Organization,
    /// A user.
    User,
    /// Anything else, by the name it has in the activity's data.
    Other(String),
}

// A derive would write an unknown kind of record as an object.
impl Serialize for ActivityObjectType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(match self {
            Self::Dataset => "package",
            Self::Group => "group",
            Self::Organization => "organization",
            Self::User => "user",
            Self::Other(name) => name,
        })
    }
}

/// How to write the differences between two versions of a record.
///
/// The enum is exhaustive: CKAN has these and refuses anything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DiffType {
    /// The changed lines marked with `+` or `-` and some lines around them, the way the `diff` program writes them.
    #[default]
    Unified,
    /// The lines before and then the lines after, each with some lines around them.
    Context,
    /// An HTML table with both versions side by side.
    Html,
}
