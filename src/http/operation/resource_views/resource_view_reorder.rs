//! `resource_view_reorder`: the order of a resource's views.

use crate::model::{List, RecordId, ReorderedViews};

operation! {
    /// Changes the order of a resource's views.
    ///
    /// Calls the `resource_view_reorder` action. You need to be allowed to edit the dataset.
    ///
    /// ```
    /// use ckan::http::operation::ResourceViewReorder;
    ///
    /// let reorder = ResourceViewReorder::builder("a1b2").order(["g7h8", "e5f6"]).build();
    /// # let _ = reorder;
    /// ```
    ResourceViewReorder, ResourceViewReorderBuilder: "resource_view_reorder" -> ReorderedViews;
    start {
        /// The resource.
        id: RecordId,
    }
    required {
        /// The views in their new order. Any you leave out follow them, in the order they had.
        #[builder(into)]
        order: List<RecordId>,
    }
}
