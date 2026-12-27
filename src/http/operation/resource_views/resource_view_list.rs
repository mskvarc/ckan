//! `resource_view_list`: the views of a resource.

use crate::model::{RecordId, ResourceView};

operation! {
    /// Lists a resource's views, in their order.
    ///
    /// Calls the `resource_view_list` action, which leaves out views whose plugin is turned off.
    ///
    /// ```
    /// use ckan::http::operation::ResourceViewList;
    ///
    /// let list = ResourceViewList::builder("a1b2").build();
    /// # let _ = list;
    /// ```
    ResourceViewList, ResourceViewListBuilder: "resource_view_list" -> Vec<ResourceView>;
    start {
        /// The resource.
        id: RecordId,
    }
}
