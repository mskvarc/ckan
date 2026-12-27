//! A dataset as a site returns it.

use crate::model::{
    DatasetGroup,
    DatasetName,
    DatasetOrganization,
    DatasetType,
    Extra,
    LicenseId,
    OtherFields,
    RawJson,
    RecordId,
    Resource,
    State,
    Tag,
    Visibility,
    null::null_as_default,
};
use jiff::civil::DateTime;

/// Generates the two types for a dataset that a site returns, from one list of fields: `pub struct $whole`, and `pub
/// struct $grouped` for a dataset inside a group or an organization.
///
/// CKAN writes a dataset the same way wherever it returns one, except for its lists. Those go in `lists`, each with the
/// type of its items. In `$whole` a list is a `Vec`, which is empty if the list isn't in the answer. In `$grouped` it's
/// an `Option`, which is `None` in that case. Every other field goes in `fields`, written as in any struct that derives
/// `Serialize` and `Deserialize`. `$whole_text` and `$grouped_text` are the names of the structs again, as texts. The
/// doc comment before each name ends up on that struct.
macro_rules! dataset_records {
    (
        $(#[doc = $whole_doc:literal])* $whole:ident as $whole_text:literal,
        $(#[doc = $grouped_doc:literal])* $grouped:ident as $grouped_text:literal,
        fields { $($(#[doc = $doc:literal])* $(#[serde $rule:tt])? pub $field:ident: $type:ty),* $(,)? }
        lists { $($(#[doc = $list_doc:literal])* pub $list:ident: $item:ty),* $(,)? }
    ) => {
        tolerant_record! {
            $(#[doc = $whole_doc])*
            #[derive(Debug, Clone, PartialEq, Eq)]
            #[non_exhaustive]
            pub struct $whole as $whole_text {
                $($(#[doc = $doc])* $(#[serde $rule])? pub $field: $type,)*
                $($(#[doc = $list_doc])* #[serde(default)] pub $list: Vec<$item>,)*
                /// Data that plugins keep with the dataset, by plugin name. Only a sysadmin who asks for it gets it.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub plugin_data: Option<OtherFields>,
                /// The fields that plugins added, in the order the site sent them.
                #[serde(flatten)]
                pub other: OtherFields,
            }
        }

        tolerant_record! {
            $(#[doc = $grouped_doc])*
            #[derive(Debug, Clone, PartialEq, Eq)]
            #[non_exhaustive]
            pub struct $grouped as $grouped_text {
                $($(#[doc = $doc])* $(#[serde $rule])? pub $field: $type,)*
                $(
                    $(#[doc = $list_doc])*
                    ///
                    /// It's `None` when the site left the list out, which tells you nothing about what the dataset has.
                    #[serde(skip_serializing_if = "Option::is_none")]
                    pub $list: Option<Vec<$item>>,
                )*
                /// Data that plugins keep with the dataset, by plugin name. Only a sysadmin who asks for it gets it.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub plugin_data: Option<OtherFields>,
                /// The fields that plugins added, in the order the site sent them.
                #[serde(flatten)]
                pub other: OtherFields,
            }
        }
    };
}

dataset_records! {
    /// A dataset as a site returns it, with its resources.
    ///
    /// Fields defined by the site's plugins are in [`other`](Self::other), and [`OtherFields::read`] turns them into a
    /// type of your own:
    ///
    /// ```
    /// use ckan::model::Dataset;
    /// use serde::Deserialize;
    ///
    /// /// The fields one portal adds to every dataset.
    /// #[derive(Deserialize)]
    /// struct Coverage {
    ///     spatial_coverage: String,
    ///     update_interval: Option<String>,
    /// }
    ///
    /// fn covered(dataset: &Dataset) -> anyhow::Result<String> {
    ///     let coverage: Coverage = dataset.other.read()?;
    ///     Ok(coverage.spatial_coverage)
    /// }
    /// # let _ = covered;
    /// ```
    ///
    /// To write a dataset, use a [`DatasetDraft`](crate::model::DatasetDraft) or
    /// [`DatasetChanges`](crate::model::DatasetChanges), which have only the fields a client can set.
    ///
    /// Times are in UTC, and CKAN sends them without an offset.
    ///
    /// The dataset is whole: if a list isn't in the answer, the dataset doesn't have it, and it's empty here. A portal
    /// whose plugins define every field returns no `extras` at all. A dataset inside a group or an organization is a
    /// [`GroupedDataset`] instead, because CKAN 2.10 returns it there without its lists.
    ///
    /// A portal can send something else where CKAN itself has text, such as a title in several languages. If the field
    /// is optional it's `None` here, and you'll find the original value in [`other`](Self::other).
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    Dataset as "Dataset",
    /// A dataset as it appears inside a group or an organization that a site returns.
    ///
    /// It has the same fields as a [`Dataset`], but its lists are `None` when the site left them out. CKAN 2.10 leaves
    /// out every list here that isn't empty, so a missing list tells you nothing about what the dataset has. The
    /// numbers of resources and tags are right either way.
    ///
    /// ```
    /// use ckan::model::GroupedDataset;
    ///
    /// // A dataset with three resources and no tags, as CKAN 2.10 returns it inside its organization.
    /// let grouped: GroupedDataset = serde_json::from_str(
    ///     r#"{"id": "a1b2", "name": "air-quality-2025", "isopen": true, "type": "dataset",
    ///         "metadata_modified": "2025-01-31T12:00:00", "num_resources": 3, "num_tags": 0, "tags": []}"#,
    /// )?;
    /// assert_eq!((grouped.num_resources, grouped.resources), (3, None));
    /// assert_eq!(grouped.tags, Some(Vec::new()));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// You can't turn it into a [`DatasetDraft`](crate::model::DatasetDraft), because a draft says what a dataset has,
    /// and an update removes whatever its draft leaves out. `package_show` and a search return the whole dataset, as a
    /// [`Dataset`].
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    GroupedDataset as "GroupedDataset",
    fields {
        /// The id.
        pub id: RecordId,
        /// The name, which the dataset's address on the site ends with.
        pub name: DatasetName,
        /// The title.
        pub title: Option<String>,
        /// The description, in Markdown.
        pub notes: Option<String>,
        /// The address of the dataset's source, which can be any text.
        pub url: Option<String>,
        /// The version of the data.
        pub version: Option<String>,
        /// The author's name.
        pub author: Option<String>,
        /// The author's e-mail address.
        pub author_email: Option<String>,
        /// The maintainer's name.
        pub maintainer: Option<String>,
        /// The maintainer's e-mail address.
        pub maintainer_email: Option<String>,
        /// The license, by its id.
        pub license_id: Option<LicenseId>,
        /// The license's name, or `None` if the site doesn't know the license.
        pub license_title: Option<String>,
        /// The address of the license's text, or `None` if the site doesn't know one.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub license_url: Option<String>,
        /// Whether the license is an open one.
        pub isopen: bool,
        /// Who may see the dataset.
        #[serde(default, rename = "private", deserialize_with = "null_as_default")]
        pub visibility: Visibility,
        /// The state. It's `None` when an old database has none, and searches don't find such a dataset.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub state: Option<State>,
        /// The type.
        #[serde(rename = "type")]
        pub dataset_type: DatasetType,
        /// The id of the organization the dataset belongs to.
        pub owner_org: Option<RecordId>,
        /// The organization the dataset belongs to.
        pub organization: Option<DatasetOrganization>,
        /// The user who created the dataset.
        pub creator_user_id: Option<RecordId>,
        /// When the dataset was created. It's `None` when an old database doesn't say, and searches don't find such a
        /// dataset.
        pub metadata_created: Option<DateTime>,
        /// When the dataset or one of its resources last changed.
        pub metadata_modified: DateTime,
        /// How many resources the dataset has.
        pub num_resources: u64,
        /// How many tags the dataset has.
        pub num_tags: u64,
    }
    lists {
        /// The resources, in order.
        pub resources: Resource,
        /// The tags.
        pub tags: Tag,
        /// The groups the dataset belongs to.
        pub groups: DatasetGroup,
        /// Extra fields, each a key with some text. There are none on a portal whose plugins define all of its fields.
        pub extras: Extra,
        /// The relationships in which this dataset is the subject, as the site stores them. CKAN doesn't update this
        /// list when a relationship is created, so it can be wrong. `package_relationships_list` is right even then,
        /// and returns the relationships with the names of the datasets.
        pub relationships_as_subject: RawJson,
        /// The relationships in which this dataset is the object, as the site stores them.
        pub relationships_as_object: RawJson,
    }
}
