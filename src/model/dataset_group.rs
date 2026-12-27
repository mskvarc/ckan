//! The groups and the organization of a dataset.

use crate::model::{GroupName, GroupType, OrganizationName, OtherFields, RecordId, State, null::null_as_default};
use jiff::civil::DateTime;

tolerant_record! {
    /// A group a dataset belongs to, as it appears in the dataset.
    ///
    /// A portal can send something else where CKAN itself has text, such as a title in several languages. If the field
    /// is optional it's `None` here, and you'll find the original value in [`other`](Self::other).
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub struct DatasetGroup as "DatasetGroup" {
        /// The id.
        pub id: RecordId,
        /// The name, which the group's address on the site ends with.
        pub name: GroupName,
        /// The title.
        pub title: Option<String>,
        /// The text to show: the title, or the name if there's no title. CKAN always sends it, but it's `None` on a
        /// portal that has it in several languages.
        pub display_name: Option<String>,
        /// The description, in Markdown.
        pub description: Option<String>,
        /// The address of the group's image, or an empty text.
        pub image_display_url: Option<String>,
        /// The fields that plugins added.
        #[serde(flatten)]
        pub other: OtherFields,
    }
}

tolerant_record! {
    /// The organization a dataset belongs to, as it appears in the dataset.
    ///
    /// A portal can send something else where CKAN itself has text, such as a title in several languages. If the field
    /// is optional it's `None` here, and you'll find the original value in [`other`](Self::other).
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub struct DatasetOrganization as "DatasetOrganization" {
        /// The id.
        pub id: RecordId,
        /// The name, which the organization's address on the site ends with.
        pub name: OrganizationName,
        /// The title.
        pub title: Option<String>,
        /// The description, in Markdown.
        pub description: Option<String>,
        /// The organization's image: its address, the name of an uploaded file, or an empty text.
        pub image_url: Option<String>,
        /// When the organization was created, or `None` if an old database doesn't say.
        pub created: Option<DateTime>,
        /// The state.
        pub state: State,
        /// The type.
        #[serde(rename = "type")]
        pub organization_type: GroupType,
        /// Whether this is an organization and not a group. Here it always is.
        #[serde(default, deserialize_with = "null_as_default")]
        pub is_organization: bool,
        /// Whether the organization is approved: `approved`, unless a plugin has a use for it. It's `None` when an old
        /// database doesn't say.
        pub approval_status: Option<String>,
        /// The fields that plugins added.
        #[serde(flatten)]
        pub other: OtherFields,
    }
}
