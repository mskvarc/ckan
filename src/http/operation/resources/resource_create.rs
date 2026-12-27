//! `resource_create`: a new resource in a dataset.

use crate::model::{DatasetRef, Resource, ResourceDraft};

operation! {
    /// Adds a resource to a dataset, after the ones it has.
    ///
    /// Calls the `resource_create` action. You need to be allowed to edit the dataset. The data is either a file you
    /// upload or whatever is behind the draft's `url`.
    ///
    /// The call starts from the site's search index, so it shares the problems of
    /// [`PackagePatch`](crate::http::operation::PackagePatch): it **removes a relationship** of the dataset that isn't
    /// in the index yet, and on CKAN 2.12.2 it moves a dataset back if `package_owner_org_update` has moved it.
    ///
    /// ```
    /// use ckan::{
    ///     http::{Upload, operation::ResourceCreate},
    ///     model::ResourceDraft,
    /// };
    ///
    /// let draft = ResourceDraft::builder().name("Readings").build();
    /// let create = ResourceCreate::builder("air-quality-2025", &draft)
    ///     .upload(Upload::new("readings.csv", "station,reading\nNorth,1.5\n"))
    ///     .build();
    /// # let _ = create;
    /// ```
    ///
    /// A call carries one file, so you can't send one piece by piece when the call already has another:
    ///
    /// ```compile_fail,E0277
    /// use anyhow::Result;
    /// use ckan::{
    ///     client::{Client, StreamingTransport},
    ///     http::{FileStream, Upload},
    ///     model::ResourceDraft,
    /// };
    ///
    /// async fn publish<T: StreamingTransport>(client: &Client<T>, file: FileStream) -> Result<()> {
    ///     let draft = ResourceDraft::builder().name("Readings").build();
    ///     let create = client.resources().create("air-quality-2025", &draft);
    ///     create
    ///         .upload(Upload::new("readings.csv", "station,reading\n"))
    ///         .send_streaming(file)
    ///         .await?;
    ///     Ok(())
    /// }
    /// ```
    ResourceCreate<'a>, ResourceCreateBuilder: "resource_create" -> Resource;
    start {
        /// The dataset.
        package_id: DatasetRef,
        /// The resource.
        #[serde(flatten)]
        draft: &'a ResourceDraft,
    }
    file {
        /// The file, which becomes the resource's data. For a large file, `send_streaming` uploads it piece by piece.
        #[state(Upload)]
        upload,
    }
}
