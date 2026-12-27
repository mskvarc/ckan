//! Calls for working with resources.

use crate::{
    client::{Answering, Client, Downloading, ResultOnly, Transport},
    http::{
        download::ResourceDownload,
        operation::{
            FormatAutocomplete,
            ResourceCreate,
            ResourceDelete,
            ResourcePatch,
            ResourceSearch,
            ResourceShow,
            ResourceUpdate,
            builders::{
                FormatAutocompleteBuilder,
                ResourceCreateBuilder,
                ResourceDeleteBuilder,
                ResourcePatchBuilder,
                ResourceSearchBuilder,
                ResourceShowBuilder,
                ResourceUpdateBuilder,
            },
        },
    },
    model::{DatasetRef, List, RecordId, ResourceChanges, ResourceDraft, ResourceTerm},
};

/// Calls for working with resources, from [`Client::resources`].
///
/// Each one is a builder that ends with `send()`.
///
/// Creating, changing or deleting a resource also removes any relationship of its dataset that was created since the
/// dataset last changed. [`PackagePatch`](crate::http::operation::PackagePatch) explains why.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     http::Upload,
///     model::ResourceDraft,
/// };
///
/// async fn upload<T: Transport>(client: &Client<T>) -> Result<()> {
///     let draft = ResourceDraft::builder().name("Readings").build();
///     let readings = client
///         .resources()
///         .create("air-quality-2025", &draft)
///         .upload(Upload::new("readings.csv", "station,reading\nNorth,1.5\n"))
///         .send()
///         .await?;
///     let file = client
///         .resources()
///         .download("air-quality-2025", &readings.id)
///         .send()
///         .await?;
///     println!("{} bytes", file.content.len());
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Resources<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Resources<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Resources<'c, T, M> {
        Resources { client }
    }

    /// Shows a resource: `resource_show`.
    pub fn show(&self, resource: impl Into<RecordId>) -> ResourceShowBuilder<&'c Client<T, M>> {
        ResourceShow::by(self.client, resource)
    }

    /// Searches the resources of all public datasets: `resource_search`.
    pub fn search(&self, conditions: impl Into<List<ResourceTerm>>) -> ResourceSearchBuilder<&'c Client<T, M>> {
        ResourceSearch::by(self.client, conditions)
    }

    /// Adds a resource to a dataset: `resource_create`.
    pub fn create<'a>(&self, dataset: impl Into<DatasetRef>, draft: &'a ResourceDraft) -> ResourceCreateBuilder<'a, &'c Client<T, M>> {
        ResourceCreate::by(self.client, dataset, draft)
    }

    /// Replaces a resource: `resource_update`.
    ///
    /// The resource loses some of what the draft doesn't set, and [`ResourceUpdate`] lists what. If you want to keep
    /// all of it, use [`patch`](Self::patch). CKAN 2.12.2 refuses to replace a file on a site with a configured
    /// storage.
    pub fn update<'a>(&self, resource: impl Into<RecordId>, draft: &'a ResourceDraft) -> ResourceUpdateBuilder<'a, &'c Client<T, M>> {
        ResourceUpdate::by(self.client, resource, draft)
    }

    /// Changes individual fields of a resource: `resource_patch`.
    ///
    /// CKAN 2.12.2 refuses to replace a file on a site with a configured storage.
    pub fn patch<'a>(&self, resource: impl Into<RecordId>, changes: &'a ResourceChanges) -> ResourcePatchBuilder<'a, &'c Client<T, M>> {
        ResourcePatch::by(self.client, resource, changes)
    }

    /// Removes a resource from its dataset: `resource_delete`.
    pub fn delete(&self, resource: impl Into<RecordId>) -> ResourceDeleteBuilder<&'c Client<T, M>> {
        ResourceDelete::by(self.client, resource)
    }

    /// Suggests formats that match what a user has typed: `format_autocomplete`.
    pub fn format_autocomplete(&self, typed: impl Into<String>) -> FormatAutocompleteBuilder<&'c Client<T, M>> {
        FormatAutocomplete::by(self.client, typed)
    }
}

impl<'c, T: Transport, M: Answering> Resources<'c, T, M> {
    /// Downloads a resource's file. This isn't an action: it uses the address the web interface downloads from.
    #[must_use]
    pub fn download(&self, dataset: impl Into<DatasetRef>, resource: impl Into<RecordId>) -> Downloading<'c, T, ResourceDownload, M> {
        self.client.download(ResourceDownload::new(dataset, resource))
    }
}
