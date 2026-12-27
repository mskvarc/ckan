//! `package_create`: a new dataset.

use crate::model::{Dataset, DatasetDraft, List, RecordId, ResourceDraft};
use jiff::civil::DateTime;

operation! {
    /// Creates a dataset.
    ///
    /// Calls the `package_create` action. You need to be allowed to create datasets in the organization.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::PackageCreate,
    ///     model::{DatasetDraft, ResourceDraft},
    /// };
    ///
    /// let draft = DatasetDraft::builder()
    ///     .name("air-quality-2025")
    ///     .owner_org("environment-agency")
    ///     .build()?;
    /// let readings = ResourceDraft::builder()
    ///     .url("https://example.org/readings.csv")
    ///     .build();
    /// let create = PackageCreate::builder(&draft).resources([readings]).build();
    /// # let _ = create;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    PackageCreate<'a>, PackageCreateBuilder: "package_create" -> Dataset;
    start {
        /// The dataset.
        #[serde(flatten)]
        draft: &'a DatasetDraft,
    }
    optional {
        /// The id. CKAN chooses one by default. Only a sysadmin can set it, and CKAN 2.11 and later only take a UUID.
        #[builder(into)]
        id: RecordId,
        /// The resources. To upload a file, use `resource_create` once the dataset exists.
        #[builder(into)]
        resources: List<ResourceDraft>,
        /// The time to record as the last change, instead of the time of the call. Needs CKAN 2.12. CKAN takes it only
        /// from a sysadmin and silently ignores it for anyone else.
        #[since(2, 12, Misreads)]
        metadata_modified: DateTime,
    }
}
