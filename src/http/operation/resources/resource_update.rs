//! `resource_update`: overwriting a resource.

use crate::model::{RecordId, Resource, ResourceDraft};

operation! {
    /// Overwrites an existing resource.
    ///
    /// Calls the `resource_update` action. You need to be allowed to edit the dataset.
    ///
    /// CKAN doesn't replace all of it, so what happens to a field the draft doesn't set depends on the field. The
    /// resource loses its `description`, `mimetype_inner`, `resource_type`, `url_type` and the fields of plugins. It
    /// keeps its `name`, `format`, `hash`, `size`, `mimetype`, `cache_url`, `cache_last_updated`, `created` and
    /// `last_modified`. To remove one of those, put [`Change::Clear`](crate::model::Change::Clear) in the draft. That
    /// works for numbers and times too, but not for the time the resource was created. `resource_patch` keeps
    /// everything you don't name.
    ///
    /// CKAN 2.12.2 refuses to replace a resource's file when the site keeps its files in a configured storage. You'll
    /// get a validation error on `upload`. On such a site, create a new resource and delete the old one.
    ///
    /// The call starts from the site's search index, so it shares the problems of
    /// [`PackagePatch`](crate::http::operation::PackagePatch): it **removes a relationship** of the dataset that isn't
    /// in the index yet, and on CKAN 2.12.2 it moves a dataset back if `package_owner_org_update` has moved it.
    ///
    /// ```
    /// use ckan::{http::operation::ResourceUpdate, model::ResourceDraft};
    ///
    /// let draft = ResourceDraft::builder()
    ///     .name("Readings")
    ///     .url("https://example.org/readings.csv")
    ///     .build();
    /// let update = ResourceUpdate::builder("a1b2", &draft).build();
    /// # let _ = update;
    /// ```
    ResourceUpdate<'a>, ResourceUpdateBuilder: "resource_update" -> Resource;
    start {
        /// The resource to overwrite. A draft with the id of another resource is refused.
        id: RecordId,
        /// What to write over it.
        #[serde(flatten)]
        draft: &'a ResourceDraft,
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
