//! `package_resource_reorder`: the order of a dataset's resources.

use crate::model::{DatasetRef, List, RecordId, ReorderedResources};

operation! {
    /// Changes the order of a dataset's resources.
    ///
    /// Calls the `package_resource_reorder` action. You need to be allowed to edit the dataset.
    ///
    /// The call starts from the site's search index, so it shares the problems of
    /// [`PackagePatch`](crate::http::operation::PackagePatch): it **removes a relationship** of the dataset that isn't
    /// in the index yet, and on CKAN 2.12.2 it moves a dataset back if `package_owner_org_update` has moved it.
    ///
    /// ```
    /// use ckan::http::operation::PackageResourceReorder;
    ///
    /// let reorder = PackageResourceReorder::builder("air-quality-2025")
    ///     .order(["c3d4", "a1b2"])
    ///     .build();
    /// # let _ = reorder;
    /// ```
    PackageResourceReorder, PackageResourceReorderBuilder: "package_resource_reorder" -> ReorderedResources;
    start {
        /// The dataset.
        id: DatasetRef,
    }
    required {
        /// The resources in their new order. Any you don't name come after these, in the order they had.
        #[builder(into)]
        order: List<RecordId>,
    }
}
