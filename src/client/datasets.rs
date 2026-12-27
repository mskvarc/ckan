//! Calls for working with datasets.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        BulkUpdateDelete,
        BulkUpdatePrivate,
        BulkUpdatePublic,
        CurrentPackageListWithResources,
        DatasetPurge,
        PackageAutocomplete,
        PackageCreate,
        PackageDelete,
        PackageList,
        PackageOwnerOrgUpdate,
        PackagePatch,
        PackageResourceReorder,
        PackageRevise,
        PackageSearch,
        PackageShow,
        PackageUpdate,
        builders::{
            BulkUpdateDeleteBuilder,
            BulkUpdatePrivateBuilder,
            BulkUpdatePublicBuilder,
            CurrentPackageListWithResourcesBuilder,
            DatasetPurgeBuilder,
            PackageAutocompleteBuilder,
            PackageCreateBuilder,
            PackageDeleteBuilder,
            PackageListBuilder,
            PackageOwnerOrgUpdateBuilder,
            PackagePatchBuilder,
            PackageResourceReorderBuilder,
            PackageReviseBuilder,
            PackageSearchBuilder,
            PackageShowBuilder,
            PackageUpdateBuilder,
        },
    },
    model::{DatasetChanges, DatasetDraft, DatasetRef, OrganizationRef, RecordId, RecordKey},
};

/// Calls for working with datasets, from [`Client::datasets`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     model::{DatasetChanges, DatasetDraft, ResourceDraft},
///     query::solr::text,
/// };
///
/// async fn publish<T: Transport>(client: &Client<T>) -> Result<()> {
///     let datasets = client.datasets();
///     let draft = DatasetDraft::builder()
///         .name("air-quality-2025")
///         .title("Air quality 2025")
///         .owner_org("environment-agency")
///         .build()?;
///     let readings = ResourceDraft::builder()
///         .url("https://example.org/readings.csv")
///         .build();
///     let created = datasets.create(&draft).resources([readings]).send().await?;
///
///     let changes = DatasetChanges::builder().notes("Hourly means.").build()?;
///     datasets.patch(created.id, &changes).send().await?;
///
///     let found = datasets
///         .search()
///         .q(text("air quality"))
///         .rows(5)
///         .send()
///         .await?;
///     println!("{} datasets", found.count);
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Datasets<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Datasets<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Datasets<'c, T, M> {
        Datasets { client }
    }

    /// Searches the datasets: `package_search`. `pages()` returns everything it finds.
    pub fn search(&self) -> PackageSearchBuilder<&'c Client<T, M>> {
        PackageSearch::by(self.client)
    }

    /// Shows a dataset with its resources: `package_show`.
    pub fn show(&self, dataset: impl Into<DatasetRef>) -> PackageShowBuilder<&'c Client<T, M>> {
        PackageShow::by(self.client, dataset)
    }

    /// Lists the names of all public datasets: `package_list`.
    pub fn list(&self) -> PackageListBuilder<&'c Client<T, M>> {
        PackageList::by(self.client)
    }

    /// Suggests datasets that match what a user has typed: `package_autocomplete`.
    pub fn autocomplete(&self, typed: impl Into<String>) -> PackageAutocompleteBuilder<&'c Client<T, M>> {
        PackageAutocomplete::by(self.client, typed)
    }

    /// Lists the most recently changed datasets: `current_package_list_with_resources`.
    pub fn current_list_with_resources(&self) -> CurrentPackageListWithResourcesBuilder<&'c Client<T, M>> {
        CurrentPackageListWithResources::by(self.client)
    }

    /// Creates a dataset: `package_create`.
    pub fn create<'a>(&self, draft: &'a DatasetDraft) -> PackageCreateBuilder<'a, &'c Client<T, M>> {
        PackageCreate::by(self.client, draft)
    }

    /// Replaces a dataset: `package_update`.
    ///
    /// You lose whatever the draft doesn't set, while [`patch`](Self::patch) keeps what you don't name. An update also
    /// needs `resources(..)`, which says what happens to the resources. CKAN 2.12.2 fails when the dataset has a
    /// relationship.
    pub fn update<'a>(&self, dataset: impl Into<DatasetRef>, draft: &'a DatasetDraft) -> PackageUpdateBuilder<'a, &'c Client<T, M>> {
        PackageUpdate::by(self.client, dataset, draft)
    }

    /// Changes individual fields of a dataset: `package_patch`.
    ///
    /// It removes any relationship that was created since the dataset last changed, and on CKAN 2.12.2 it undoes what
    /// [`owner_org_update`](Self::owner_org_update) did. [`PackagePatch`] explains why.
    pub fn patch<'a>(&self, dataset: impl Into<DatasetRef>, changes: &'a DatasetChanges) -> PackagePatchBuilder<'a, &'c Client<T, M>> {
        PackagePatch::by(self.client, dataset, changes)
    }

    /// Changes a dataset at any depth, but only while it has the values you name: `package_revise`.
    ///
    /// It has the same problems as [`patch`](Self::patch).
    pub fn revise(&self, dataset: impl Into<RecordKey>) -> PackageReviseBuilder<&'c Client<T, M>> {
        PackageRevise::by(self.client, dataset)
    }

    /// Deletes a dataset, though a sysadmin can bring it back: `package_delete`.
    pub fn delete(&self, dataset: impl Into<DatasetRef>) -> PackageDeleteBuilder<&'c Client<T, M>> {
        PackageDelete::by(self.client, dataset)
    }

    /// Removes a dataset for good: `dataset_purge`. Sysadmins only.
    pub fn purge(&self, dataset: impl Into<DatasetRef>) -> DatasetPurgeBuilder<&'c Client<T, M>> {
        DatasetPurge::by(self.client, dataset)
    }

    /// Changes the order of a dataset's resources: `package_resource_reorder`.
    pub fn resource_reorder(&self, dataset: impl Into<DatasetRef>) -> PackageResourceReorderBuilder<&'c Client<T, M>> {
        PackageResourceReorder::by(self.client, dataset)
    }

    /// Moves a dataset to another organization: `package_owner_org_update`. Sysadmins only.
    ///
    /// CKAN 2.12.2 keeps showing the old organization, and the next [`patch`](Self::patch) moves the dataset back. A
    /// patch with a new `owner_org` has neither problem.
    pub fn owner_org_update(&self, dataset: impl Into<DatasetRef>, organization: impl Into<OrganizationRef>) -> PackageOwnerOrgUpdateBuilder<&'c Client<T, M>> {
        PackageOwnerOrgUpdate::by(self.client, dataset, organization)
    }

    /// Makes datasets of an organization private: `bulk_update_private`. It takes ids, not names.
    pub fn bulk_update_private(&self, organization: impl Into<RecordId>) -> BulkUpdatePrivateBuilder<&'c Client<T, M>> {
        BulkUpdatePrivate::by(self.client, organization)
    }

    /// Makes datasets of an organization public: `bulk_update_public`. It takes ids, not names.
    pub fn bulk_update_public(&self, organization: impl Into<RecordId>) -> BulkUpdatePublicBuilder<&'c Client<T, M>> {
        BulkUpdatePublic::by(self.client, organization)
    }

    /// Deletes datasets of an organization: `bulk_update_delete`. It takes ids, not names.
    pub fn bulk_update_delete(&self, organization: impl Into<RecordId>) -> BulkUpdateDeleteBuilder<&'c Client<T, M>> {
        BulkUpdateDelete::by(self.client, organization)
    }
}
