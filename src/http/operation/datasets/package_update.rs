//! `package_update`: replacing a dataset.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::{CkanVersion, Dataset, DatasetDraft, DatasetRef, Resources},
};
use jiff::civil::DateTime;

operation! {
    /// Replaces the dataset that's there with the one in your draft.
    ///
    /// Whatever the draft doesn't set, the dataset loses, except for its visibility: a private dataset stays private.
    ///
    /// Calls the `package_update` action. You need to be allowed to edit the dataset. To change single fields and keep
    /// the rest, use `package_patch`.
    ///
    /// You have to say what happens to the resources, because the releases differ in what they do when a call doesn't:
    /// CKAN 2.12 keeps them, and an older site removes all of them. That's why [`Resources::Keep`] is only sent to a
    /// site that's known to run CKAN 2.12 or later. For any other site, send back the resources the dataset has:
    ///
    /// ```
    /// use anyhow::Result;
    /// use ckan::{
    ///     client::{Client, Transport},
    ///     model::DatasetDraft,
    /// };
    ///
    /// async fn rewrite<T: Transport>(client: &Client<T>, draft: &DatasetDraft) -> Result<()> {
    ///     let datasets = client.datasets();
    ///     let current = datasets.show("air-quality-2025").send().await?;
    ///     datasets
    ///         .update("air-quality-2025", draft)
    ///         .resources(current.resources)
    ///         .send()
    ///         .await?;
    ///     Ok(())
    /// }
    /// ```
    ///
    /// CKAN 2.12.2 can't update a dataset that has a relationship with another one: it answers with an `Internal` error
    /// and changes nothing. `package_patch` works, but it removes the relationship.
    ///
    /// On CKAN 2.12 the answer lists the dataset among its changed entities, unless nothing changed.
    PackageUpdate<'a>, PackageUpdateBuilder: "package_update" -> Dataset;
    start {
        /// The dataset that's there.
        id: DatasetRef,
        /// The dataset that takes its place.
        #[serde(flatten)]
        draft: &'a DatasetDraft,
    }
    required {
        /// What happens to the resources: [`Resources::Keep`], or the resources the dataset has from now on. A resource
        /// with the `id` of one the dataset already has keeps some of what its draft doesn't set, as with
        /// `resource_update`.
        #[builder(into)]
        #[serde(skip_serializing_if = "Resources::is_keep")]
        resources: Resources,
    }
    optional {
        /// The time to record as the last change, instead of the time of the call. Needs CKAN 2.12. CKAN takes it only
        /// from a sysadmin and silently ignores it for anyone else.
        #[since(2, 12, Misreads)]
        metadata_modified: DateTime,
    }
    requirement |update| Requirement::any().and(update.resources.is_keep().then(|| {
        Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads).of_argument("resources")
    }));
}
