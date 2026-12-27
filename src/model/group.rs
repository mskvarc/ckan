//! Groups and organizations as a site returns them.

use crate::model::{
    Capacity,
    Extra,
    GroupName,
    GroupType,
    GroupedDataset,
    OrganizationName,
    OtherFields,
    ParentGroup,
    ParentOrganization,
    RecordId,
    State,
    User,
    null::null_as_default,
};
use jiff::civil::DateTime;

/// Generates `pub struct $name`, a group or an organization as a site returns it. CKAN keeps both in one table and
/// writes both the same way.
///
/// `$text` is the name of the struct again, as a text, and `$noun` is what the documentation calls it. `$record_name`
/// is the type of its name, `$type_field` is the field with its type, and `$parent` is a parent as it appears here. The
/// doc comment written first ends up on the struct.
macro_rules! group_record {
    ($(#[doc = $doc:literal])* $name:ident as $text:literal, $noun:literal, $record_name:ident, $type_field:ident, $parent:ident) => {
        tolerant_record! {
            $(#[doc = $doc])*
            ///
            /// Most of its lists are there only if the call asks for them, and are `None` otherwise. Times are in UTC,
            /// and CKAN sends them without an offset.
            ///
            /// A portal can send something else where CKAN itself has text, such as a title in several languages. If
            /// the field is optional it's `None` here, and you'll find the original value in [`other`](Self::other).
            ///
            /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
            #[derive(Debug, Clone, PartialEq, Eq)]
            #[non_exhaustive]
            pub struct $name as $text {
                /// The id.
                pub id: RecordId,
                #[doc = concat!("The name, which the ", $noun, "'s address on the site ends with.")]
                pub name: $record_name,
                /// The title.
                pub title: Option<String>,
                /// The text to show: the title, or the name if there's no title. CKAN always sends it, but it's `None`
                /// on a portal that has it in several languages.
                pub display_name: Option<String>,
                /// The description, in Markdown.
                pub description: Option<String>,
                /// The type.
                #[serde(rename = "type")]
                pub $type_field: GroupType,
                /// The state. It's `None` when an old database has none, and lists leave such a record out.
                pub state: Option<State>,
                #[doc = concat!(
                    "Whether the ", $noun, " is approved: `approved`, unless a plugin has a use for it. It's `None` when an ",
                    "old database doesn't say."
                )]
                pub approval_status: Option<String>,
                /// Whether this is an organization and not a group.
                #[serde(default, deserialize_with = "null_as_default")]
                pub is_organization: bool,
                #[doc = concat!("The ", $noun, "'s image: its address, the name of an uploaded file, or an empty text.")]
                pub image_url: Option<String>,
                /// The image's address, or an empty text.
                pub image_display_url: Option<String>,
                #[doc = concat!("When the ", $noun, " was created. It's `None` when an old database doesn't say.")]
                pub created: Option<DateTime>,
                #[doc = concat!("How many datasets the ", $noun, " has.")]
                /// An organization's private datasets are counted for those who may see them. A group's private ones
                /// aren't counted by `group_show` for anyone.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub package_count: Option<u64>,
                #[doc = concat!("How many users the ", $noun, " has, if the call asks for it.")]
                #[serde(skip_serializing_if = "Option::is_none")]
                pub member_count: Option<u64>,
                /// How many users follow it. It's also 0 when CKAN didn't count them, which happens in a list and when
                /// the call asks to leave the number out.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub num_followers: Option<u64>,
                /// The role of the user that a list is about.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub capacity: Option<Capacity>,
                /// The users, each with a role in [`User::capacity`].
                #[serde(skip_serializing_if = "Option::is_none")]
                pub users: Option<Vec<User>>,
                #[doc = concat!(
                    "The parents of the ", $noun, ": the ", $noun, "s above it. CKAN's own documentation has it the other ",
                    "way round and calls them sub-groups."
                )]
                #[serde(skip_serializing_if = "Option::is_none")]
                pub groups: Option<Vec<$parent>>,
                /// Extra fields, each a key with some text.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub extras: Option<Vec<Extra>>,
                /// The first datasets: 10, unless the site is configured differently. CKAN 2.10 returns them without
                /// their lists. A search returns all of them, and each one whole.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub packages: Option<Vec<GroupedDataset>>,
                /// The fields that plugins added, in the order the site sent them.
                #[serde(flatten)]
                pub other: OtherFields,
            }
        }
    };
}

group_record! {
    /// A group as a site returns it: datasets on one subject, no matter who publishes them.
    ///
    /// To write a group, use a [`GroupDraft`](crate::model::GroupDraft) or
    /// [`GroupChanges`](crate::model::GroupChanges), which have only the fields a client can set.
    Group as "Group", "group", GroupName, group_type, ParentGroup
}

group_record! {
    /// An organization as a site returns it: it publishes datasets, and a dataset belongs to at most one organization.
    ///
    /// To write an organization, use an [`OrganizationDraft`](crate::model::OrganizationDraft) or
    /// [`OrganizationChanges`](crate::model::OrganizationChanges), which have only the fields a client can set.
    Organization as "Organization", "organization", OrganizationName, organization_type, ParentOrganization
}
