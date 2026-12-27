//! `resource_view_show`: one view.

use crate::model::{RecordId, ResourceView};

operation! {
    /// Shows a view of a resource.
    ///
    /// Calls the `resource_view_show` action.
    ///
    /// ```
    /// use ckan::http::operation::ResourceViewShow;
    ///
    /// let show = ResourceViewShow::builder("e5f6").build();
    /// # let _ = show;
    /// ```
    ResourceViewShow, ResourceViewShowBuilder: "resource_view_show" -> ResourceView;
    start {
        /// The view.
        id: RecordId,
    }
}
