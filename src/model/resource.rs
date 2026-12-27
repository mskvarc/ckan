//! A resource as a site returns it.

use crate::model::{FileHash, MediaTypeText, OtherFields, RecordId, ResourceFormat, ResourceType, State, UrlType, null::null_as_default};
use jiff::civil::DateTime;

tolerant_record! {
    /// A resource of a dataset as a site returns it: a file, a link or a table.
    ///
    /// It converts into a [`ResourceDraft`](crate::model::ResourceDraft), which has only the fields you can set.
    ///
    /// Times are in UTC, and CKAN sends them without an offset.
    ///
    /// A portal can send something else where CKAN itself has text, such as a title in several languages. If the field
    /// is optional it's `None` here, and you'll find the original value in [`other`](Self::other).
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub struct Resource as "Resource" {
        /// The id.
        pub id: RecordId,
        /// The dataset the resource belongs to.
        pub package_id: RecordId,
        /// The position among the dataset's resources, starting at 0. CKAN sets it whenever it writes the dataset, and
        /// it's `None` when something else wrote the resource.
        pub position: Option<u64>,
        /// The address of the data. It can be any text, and it's empty when the resource has no data.
        pub url: String,
        /// The name.
        pub name: Option<String>,
        /// The description, in Markdown.
        pub description: Option<String>,
        /// The format, or an empty text if it isn't known.
        #[serde(default, deserialize_with = "null_as_default")]
        pub format: ResourceFormat,
        /// The checksum of the data, or an empty text.
        #[serde(default, deserialize_with = "null_as_default")]
        pub hash: FileHash,
        /// The size of the data in bytes, as its publisher wrote it. CKAN takes negative numbers too.
        pub size: Option<i64>,
        /// The media type of the data.
        pub mimetype: Option<MediaTypeText>,
        /// The media type of what's inside an archive.
        pub mimetype_inner: Option<MediaTypeText>,
        /// The kind of resource.
        pub resource_type: Option<ResourceType>,
        /// Who keeps the data behind the address, or `None` for a link.
        pub url_type: Option<UrlType>,
        /// The address of a copy of the data.
        pub cache_url: Option<String>,
        /// When the copy was made.
        pub cache_last_updated: Option<DateTime>,
        /// When the resource was created. It's `None` when an old database doesn't say.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub created: Option<DateTime>,
        /// When the data last changed.
        pub last_modified: Option<DateTime>,
        /// When the resource was last changed. Like [`created`](Self::created), it's `None` when an old database
        /// doesn't say.
        pub metadata_modified: Option<DateTime>,
        /// The state.
        pub state: State,
        /// Whether the data is in the `DataStore`. CKAN 2.12 leaves this out when it answers `resource_search`.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub datastore_active: Option<bool>,
        /// The fields that plugins added, in the order the site sent them.
        #[serde(flatten)]
        pub other: OtherFields,
    }
}
