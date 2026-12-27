//! `resource_patch`: changing individual fields of a resource.

use crate::model::{RecordId, Resource, ResourceChanges};

operation! {
    /// Changes individual fields of a resource and keeps the rest.
    ///
    /// Calls the `resource_patch` action. You need to be allowed to edit the dataset.
    ///
    /// CKAN 2.12.2 refuses to replace a resource's file when the site keeps its files in a configured storage. You'll
    /// get a validation error on `upload`. On such a site, create a new resource and delete the old one.
    ///
    /// The call starts from the site's search index, so it shares the problems of
    /// [`PackagePatch`](crate::http::operation::PackagePatch): it **removes a relationship** of the dataset that isn't
    /// in the index yet, and on CKAN 2.12.2 it moves a dataset back if `package_owner_org_update` has moved it.
    ///
    /// ```
    /// use ckan::{http::operation::ResourcePatch, model::ResourceChanges};
    ///
    /// let changes = ResourceChanges::builder().description("Hourly means").build();
    /// let patch = ResourcePatch::builder("a1b2", &changes).build();
    /// # let _ = patch;
    /// ```
    ResourcePatch<'a>, ResourcePatchBuilder: "resource_patch" -> Resource;
    start {
        /// The resource.
        id: RecordId,
        /// What to change.
        #[serde(flatten)]
        changes: &'a ResourceChanges,
    }
    optional {
        /// Removes the resource's uploaded file. From then on its data is behind the new `url`.
        #[builder(with = || true)]
        clear_upload: bool,
    }
    file {
        /// The file, which becomes the resource's data. For a large file, `send_streaming` uploads it piece by piece.
        #[state(Upload)]
        upload,
    }
}
