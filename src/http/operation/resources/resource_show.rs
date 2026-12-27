//! `resource_show`: one resource.

use crate::model::{RecordId, Resource};

operation! {
    /// Shows a resource.
    ///
    /// Calls the `resource_show` action.
    ///
    /// ```
    /// use ckan::http::operation::ResourceShow;
    ///
    /// let show = ResourceShow::builder("a1b2").build();
    /// # let _ = show;
    /// ```
    ResourceShow, ResourceShowBuilder: "resource_show" -> Resource;
    start {
        /// The resource. You can only look it up by its id, because other resources can have the same name.
        id: RecordId,
    }
}
