//! Groups and organizations as a client writes them.

use crate::model::{
    Change,
    DraftError,
    Extra,
    Group,
    GroupName,
    IncompleteRecord,
    List,
    Organization,
    OrganizationName,
    OtherFields,
    ParentGroupDraft,
    ParentOrganizationDraft,
    State,
    Unchecked,
};

/// Generates the two documents a client uses to write a group or an organization, `$draft` and `$changes`, the
/// `build()` of their builders, and the conversion from a `$record` into a `$draft`. CKAN has the same fields for both
/// kinds.
///
/// `$noun` is what the documentation calls it, `$record` is the type a site returns, `$record_name` is the type of its
/// name, and `$parent` is a parent as a client writes it. The doc comment before each name ends up on that struct.
macro_rules! group_drafts {
    (
        $noun:literal, $record:ident, $record_name:ident, $parent:ident,
        $(#[doc = $draft_doc:literal])* $draft:ident, $draft_builder:ident, $draft_state:ident,
        $(#[doc = $changes_doc:literal])* $changes:ident, $changes_builder:ident, $changes_state:ident $(,)?
    ) => {
        drafts! {
            $(#[doc = $draft_doc])*
            ///
            #[doc = concat!(
                "A [`", stringify!($record), "`](crate::model::", stringify!($record), ") converts into a draft with everything you ",
                "can set, and [`with`](Self::with) applies changes to it. The users and the datasets aren't in it."
            )]
            ///
            /// If the record came without its parents or its extra fields, the conversion fails with
            /// [`IncompleteRecord`](crate::model::IncompleteRecord), because the draft would say that it has none, and
            /// an update would then remove them.
            #[doc = concat!("`", $noun, "_show` returns both by default, and a list returns neither.")]
            ///
            /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
            #[builder(finish_fn(name = finish, vis = ""))]
            $draft,
            $(#[doc = $changes_doc])*
            ///
            /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
            #[builder(finish_fn(name = finish, vis = ""))]
            $changes,
            names {
                #[doc = concat!("The name, which the ", $noun, "'s address on the site ends with.")]
                /// No other group or organization on the site may have the same one.
                name: $record_name,
            }
            values {
                /// The title. The site shows the name if there is none.
                title: String,
                /// The description, in Markdown.
                description: String,
                /// The address of an image for the site to show. If you have a file instead, give it to the call
                /// itself.
                image_url: String,
                /// Whether it's approved, `approved` by default. CKAN itself has no use for this.
                approval_status: String,
            }
            settings {
                /// The state, active by default. CKAN takes it only from an admin, and silently ignores it from anyone
                /// else.
                state: State,
            }
            lists {
                #[doc = concat!("The parents of the ", $noun, ": the ", $noun, "s above it, each by id or name.")]
                /// An admin of a parent has the same rights here. CKAN silently leaves out any parent it doesn't find,
                /// and refuses a circle.
                groups: $parent,
                /// Extra fields, each a key with some text. A site takes them without having to define them.
                extras: Extra,
            }
        }

        // No derive can leave out what only the site writes, or refuse a record that came without one of its lists.
        impl TryFrom<$record> for $draft {
            type Error = IncompleteRecord;

            fn try_from(record: $record) -> Result<$draft, IncompleteRecord> {
                let parents = record.groups.ok_or(IncompleteRecord::Parents)?;
                let extras = record.extras.ok_or(IncompleteRecord::Extras)?;
                Ok($draft {
                    name: record.name.into(),
                    title: record.title.map(Change::Set),
                    description: record.description.map(Change::Set),
                    image_url: record.image_url.map(Change::Set),
                    approval_status: record.approval_status.map(Change::Set),
                    state: record.state,
                    groups: List::from(parents.into_iter().map(|parent| parent.name)),
                    extras: List::from(extras.into_iter().map(|extra| (extra.key, extra.value))),
                    other: record.other,
                })
            }
        }

        impl<S: $draft_state::State> $draft_builder<S> {
            /// Checks the name and builds the draft.
            ///
            /// # Errors
            ///
            /// Returns [`DraftError`] when CKAN would refuse the name.
            pub fn build(self) -> Result<$draft, DraftError>
            where
                S: $draft_state::IsComplete,
            {
                let draft = self.finish();
                DraftError::unless_none(draft.name.refused().into_iter())?;
                Ok(draft)
            }
        }

        impl<S: $changes_state::State> $changes_builder<S> {
            /// Checks the name and builds the changes.
            ///
            /// # Errors
            ///
            /// Returns [`DraftError`] when CKAN would refuse the name.
            pub fn build(self) -> Result<$changes, DraftError>
            where
                S: $changes_state::IsComplete,
            {
                let changes = self.finish();
                DraftError::unless_none(changes.name.as_ref().and_then(Unchecked::refused).into_iter())?;
                Ok(changes)
            }
        }

        impl $changes {
            /// Returns whether the changes remove all extra fields, which CKAN doesn't do before 2.12.
            #[cfg(feature = "http")]
            pub(crate) fn clears_extras(&self) -> bool {
                self.extras.as_ref().is_some_and(|extras| extras.as_slice().is_empty())
            }
        }
    };
}

group_drafts! {
    "group", Group, GroupName, ParentGroupDraft,
    /// A group to create, or to replace an existing one with.
    ///
    /// Only the name is required. Users and datasets aren't part of the draft: you give them to `group_create` and
    /// `group_update` separately, because an update has to say what becomes of the users the group already has.
    ///
    /// ```
    /// use ckan::model::GroupDraft;
    ///
    /// let draft = GroupDraft::builder()
    ///     .name("water")
    ///     .title("Water")
    ///     .groups(["environment"])
    ///     .build()?;
    /// assert_eq!(
    ///     serde_json::to_string(&draft)?,
    ///     r#"{"name":"water","title":"Water","groups":[{"name":"environment"}],"extras":[]}"#
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    GroupDraft, GroupDraftBuilder, group_draft_builder,
    /// What a patch changes in a group. Anything you don't set stays as it is.
    ///
    /// ```
    /// use ckan::model::{Change, GroupChanges};
    ///
    /// let changes = GroupChanges::builder()
    ///     .title("Water")
    ///     .description(Change::Clear)
    ///     .build()?;
    /// assert_eq!(
    ///     serde_json::to_string(&changes)?,
    ///     r#"{"title":"Water","description":""}"#
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    GroupChanges, GroupChangesBuilder, group_changes_builder,
}

group_drafts! {
    "organization", Organization, OrganizationName, ParentOrganizationDraft,
    /// An organization to create, or to replace an existing one with.
    ///
    /// Only the name is required. Users aren't part of the draft: you give them to `organization_create` and
    /// `organization_update` separately, because an update has to say what becomes of the ones the organization already
    /// has.
    ///
    /// ```
    /// use ckan::model::OrganizationDraft;
    ///
    /// let draft = OrganizationDraft::builder()
    ///     .name("environment-agency")
    ///     .title("Environment Agency")
    ///     .extras([("region", "north")])
    ///     .build()?;
    /// assert_eq!(
    ///     serde_json::to_value(&draft)?["extras"][0]["key"],
    ///     "region"
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    OrganizationDraft, OrganizationDraftBuilder, organization_draft_builder,
    /// What a patch changes in an organization. Anything you don't set stays as it is.
    ///
    /// ```
    /// use ckan::model::OrganizationChanges;
    ///
    /// let changes = OrganizationChanges::builder()
    ///     .title("Environment Agency")
    ///     .build()?;
    /// assert_eq!(
    ///     serde_json::to_string(&changes)?,
    ///     r#"{"title":"Environment Agency"}"#
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    OrganizationChanges, OrganizationChangesBuilder, organization_changes_builder,
}
