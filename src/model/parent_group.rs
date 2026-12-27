//! The parents of groups and organizations.

use crate::model::{Capacity, GroupName, GroupRef, GroupType, OrganizationName, OrganizationRef, OtherFields, RecordId, State};
use jiff::civil::DateTime;
use serde::Serialize;

/// Generates `pub struct $name`, a parent as it appears in the group or organization below it, and `pub struct $draft`,
/// a parent as you send it.
///
/// `$text` is the first struct's name again, as text, and `$noun` is what the docs call it. `$record_name` is the type
/// of its name, `$record_ref` the type of its id or name, and `$type_field` the field that holds its type. The doc
/// comment before each name goes on that struct.
macro_rules! parent_record {
    (
        $noun:literal,
        $(#[doc = $doc:literal])* $name:ident as $text:literal, $record_name:ident, $type_field:ident,
        $(#[doc = $draft_doc:literal])* $draft:ident, $record_ref:ident $(,)?
    ) => {
        tolerant_record! {
            $(#[doc = $doc])*
            ///
            /// An admin of the parent has the same rights in the one below, unless the site is configured differently.
            ///
            #[doc = concat!("`", $noun, "_show` returns only the name and the capacity. The answer to an update has the other fields too.")]
            ///
            /// A portal can send something else where CKAN itself has text, such as a title in several languages. If
            /// the field is optional it's `None` here, and you'll find the original value in [`other`](Self::other).
            ///
            /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
            #[derive(Debug, Clone, PartialEq, Eq, Hash)]
            #[non_exhaustive]
            pub struct $name as $text {
                /// The name.
                pub name: $record_name,
                /// How the two belong together: `public`, unless someone has written something else.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub capacity: Option<Capacity>,
                /// The id.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub id: Option<RecordId>,
                /// The title.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub title: Option<String>,
                /// The text to show: the title, or the name if there's no title.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub display_name: Option<String>,
                /// The description, in Markdown.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub description: Option<String>,
                /// The type.
                #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
                pub $type_field: Option<GroupType>,
                /// The state.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub state: Option<State>,
                /// Whether it's approved.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub approval_status: Option<String>,
                /// Whether it's an organization and not a group.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub is_organization: Option<bool>,
                /// The image: its address, the name of an uploaded file, or an empty text.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub image_url: Option<String>,
                /// The image's address, or an empty text.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub image_display_url: Option<String>,
                /// When it was created.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub created: Option<DateTime>,
                /// How many datasets it has.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub package_count: Option<u64>,
                /// How many users it has. CKAN 2.10 doesn't say.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub member_count: Option<u64>,
                /// Its own parents.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub groups: Option<Vec<$name>>,
                /// The fields that plugins added.
                #[serde(flatten)]
                pub other: OtherFields,
            }
        }

        $(#[doc = $draft_doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
        pub struct $draft {
            /// The parent. CKAN takes an id in this field too.
            name: $record_ref,
        }

        // No derive can convert everything that can name a parent.
        impl<N: Into<$record_ref>> From<N> for $draft {
            fn from(name: N) -> $draft {
                $draft { name: name.into() }
            }
        }
    };
}

parent_record! {
    "group",
    /// A parent of a group, as it appears in the group below it.
    ParentGroup as "ParentGroup", GroupName, group_type,
    /// A parent of a group as you send it, by id or name.
    ///
    /// ```
    /// use ckan::model::ParentGroupDraft;
    ///
    /// let parent = ParentGroupDraft::from("environment");
    /// assert_eq!(serde_json::to_string(&parent)?, r#"{"name":"environment"}"#);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ParentGroupDraft, GroupRef,
}

parent_record! {
    "organization",
    /// A parent of an organization, as it appears in the organization below it.
    ParentOrganization as "ParentOrganization", OrganizationName, organization_type,
    /// A parent of an organization as you send it, by id or name.
    ///
    /// ```
    /// use ckan::model::ParentOrganizationDraft;
    ///
    /// let parent = ParentOrganizationDraft::from("ministry-of-environment");
    /// assert_eq!(
    ///     serde_json::to_string(&parent)?,
    ///     r#"{"name":"ministry-of-environment"}"#
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ParentOrganizationDraft, OrganizationRef,
}
