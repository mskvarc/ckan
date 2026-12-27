//! Groups and users that match what someone typed.

use crate::model::{GroupName, OrganizationName, RecordId, UserName};
use serde::{Deserialize, Serialize};

/// Generates `pub struct $name`, a group or an organization that matches what a user typed. `$noun` is what the docs
/// call it, and `$record_name` the type of its name. The doc comment written first goes on the struct.
macro_rules! group_suggestion {
    ($(#[doc = $doc:literal])* $name:ident, $noun:literal, $record_name:ident) => {
        $(#[doc = $doc])*
        ///
        /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            /// The id.
            pub id: RecordId,
            #[doc = concat!("The ", $noun, "'s name.")]
            pub name: $record_name,
            /// The title.
            pub title: Option<String>,
        }
    };
}

group_suggestion! {
    /// A group that matches what a user typed.
    GroupSuggestion, "group", GroupName
}

group_suggestion! {
    /// An organization that matches what a user typed.
    OrganizationSuggestion, "organization", OrganizationName
}

/// A user who matches what someone typed.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UserSuggestion {
    /// The id.
    pub id: RecordId,
    /// The name.
    pub name: UserName,
    /// The full name.
    pub fullname: Option<String>,
}
