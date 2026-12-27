//! `package_patch`: changing single fields of a dataset.

use crate::model::{Dataset, DatasetChanges, DatasetRef, List, ResourceDraft};
use jiff::civil::DateTime;

operation! {
    /// Changes single fields of a dataset and keeps the others.
    ///
    /// Calls the `package_patch` action. You need to be allowed to edit the dataset.
    ///
    /// A patch starts from the dataset in the site's search index, which can be behind. Whatever isn't in the index yet
    /// is then undone:
    ///
    /// - A relationship with another dataset that was created since is **removed**, on every release. Patch first, and
    ///   relate the datasets afterwards.
    /// - On CKAN 2.12.2, a dataset that `package_owner_org_update` has moved goes **back to its old organization**. To
    ///   move a dataset, set `owner_org` in a patch.
    ///
    /// ```
    /// use ckan::{http::operation::PackagePatch, model::DatasetChanges};
    ///
    /// let changes = DatasetChanges::builder().title("Air quality 2025").build()?;
    /// let patch = PackagePatch::builder("air-quality-2025", &changes).build();
    /// # let _ = patch;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    PackagePatch<'a>, PackagePatchBuilder: "package_patch" -> Dataset;
    start {
        /// The dataset.
        id: DatasetRef,
        /// What to change.
        #[serde(flatten)]
        changes: &'a DatasetChanges,
    }
    optional {
        /// The resources the dataset has from now on. They replace the ones it has, and an empty list removes them all.
        #[builder(into)]
        resources: List<ResourceDraft>,
        /// The time to record as the last change, instead of the time of the call. Needs CKAN 2.12. CKAN takes it only
        /// from a sysadmin and silently ignores it for anyone else.
        #[since(2, 12, Misreads)]
        metadata_modified: DateTime,
    }
}
