//! A resource as you send it.

use crate::model::{Change, FileHash, MediaTypeText, OtherFields, RecordId, Resource, ResourceFormat, ResourceType, UrlType};
use jiff::civil::DateTime;

drafts! {
    /// A resource to create, or to replace another one with.
    ///
    /// Nothing is required. A resource with neither a file nor a `url` has no data.
    ///
    /// ```
    /// use ckan::model::ResourceDraft;
    ///
    /// let link = ResourceDraft::builder()
    ///     .name("Readings")
    ///     .url("https://example.org/readings.csv")
    ///     .format("CSV")
    ///     .build();
    /// assert_eq!(
    ///     serde_json::to_string(&link)?,
    ///     r#"{"url":"https://example.org/readings.csv","name":"Readings","format":"CSV"}"#
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// A [`Resource`] converts into a draft that keeps everything you can set, including its id. That's how you carry a
    /// dataset's resources over in a `package_update`. Only a negative size is left out, because a draft can't hold
    /// one.
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    ResourceDraft,
    /// What a patch changes in a resource. Anything you don't set stays as it is.
    ///
    /// ```
    /// use ckan::model::{Change, ResourceChanges};
    ///
    /// let changes = ResourceChanges::builder()
    ///     .description("Hourly means")
    ///     .size(Change::Clear)
    ///     .build();
    /// assert_eq!(
    ///     serde_json::to_string(&changes)?,
    ///     r#"{"description":"Hourly means","size":""}"#
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    ResourceChanges,
    names {}
    values {
        /// The address of the data, or the name of an uploaded file. CKAN takes any text.
        url: String,
        /// The name.
        name: String,
        /// The description, in Markdown.
        description: String,
        /// The format. CKAN has its own spelling for the ones it knows, `CSV` for `csv`, and guesses the format from
        /// the `url` if there is none.
        format: ResourceFormat,
        /// The checksum of the data. CKAN neither computes nor checks it.
        hash: FileHash,
        /// The size of the data in bytes. CKAN sets it for an uploaded file.
        size: u64,
        /// The media type of the data. CKAN guesses it if there is none.
        mimetype: MediaTypeText,
        /// The media type of what's inside an archive.
        mimetype_inner: MediaTypeText,
        /// The kind of resource, such as `file` or `api`. CKAN takes any text.
        resource_type: ResourceType,
        /// Who keeps the data behind the `url`. CKAN sets `upload` for an uploaded file and `datastore` for a table.
        url_type: UrlType,
        /// The address of a copy of the data.
        cache_url: String,
        /// When the copy was made.
        cache_last_updated: DateTime,
        /// When the data last changed. CKAN sets it when a file is uploaded.
        last_modified: DateTime,
    }
    settings {
        /// The id. If a new resource has none, CKAN chooses one, and from 2.11 it refuses an id that isn't a UUID. In
        /// `package_update` the id says which of the dataset's resources this is.
        #[builder(into)]
        id: RecordId,
        /// When the resource was created. CKAN sets it if you don't.
        created: DateTime,
    }
    lists {}
}

// No derive can leave out the fields that only the site writes. A client does have to send `datastore_active` back:
// CKAN keeps it with the plugins' fields, and an update without it says that the resource has no table.
impl From<Resource> for ResourceDraft {
    fn from(resource: Resource) -> ResourceDraft {
        let size = resource.size.and_then(|size| u64::try_from(size).ok());
        ResourceDraft {
            id: Some(resource.id),
            url: Some(Change::Set(resource.url)),
            name: resource.name.map(Change::Set),
            description: resource.description.map(Change::Set),
            format: Some(Change::Set(resource.format)),
            hash: Some(Change::Set(resource.hash)),
            size: size.map(Change::Set),
            mimetype: resource.mimetype.map(Change::Set),
            mimetype_inner: resource.mimetype_inner.map(Change::Set),
            resource_type: resource.resource_type.map(Change::Set),
            url_type: resource.url_type.map(Change::Set),
            cache_url: resource.cache_url.map(Change::Set),
            cache_last_updated: resource.cache_last_updated.map(Change::Set),
            created: resource.created,
            last_modified: resource.last_modified.map(Change::Set),
            other: match resource.datastore_active {
                Some(active) => resource.other.with("datastore_active", active),
                None => resource.other,
            },
        }
    }
}
