//! `resource_view_delete`: removing a view from its resource.

use crate::model::RecordId;

operation! {
    /// Removes a view from its resource.
    ///
    /// Calls the `resource_view_delete` action. You need to be allowed to edit the dataset.
    ///
    /// ```
    /// use ckan::http::operation::ResourceViewDelete;
    ///
    /// let delete = ResourceViewDelete::builder("e5f6").build();
    /// # let _ = delete;
    /// ```
    ResourceViewDelete, ResourceViewDeleteBuilder: "resource_view_delete" -> ();
    start {
        /// The view.
        id: RecordId,
    }
}
