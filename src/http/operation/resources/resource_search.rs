//! `resource_search`: finding resources by what's in their fields.

use crate::model::{FoundResources, List, ResourceField, ResourceTerm};

operation! {
    /// Searches the resources of all public datasets.
    ///
    /// Calls the `resource_search` action, which looks in the database instead of the search index. It returns every
    /// resource it finds unless you set a limit.
    ///
    /// ```
    /// use ckan::http::operation::ResourceSearch;
    ///
    /// let search = ResourceSearch::builder([("format", "csv"), ("name", "readings")])
    ///     .order_by("created")
    ///     .limit(50)
    ///     .build();
    /// # let _ = search;
    /// ```
    ResourceSearch, ResourceSearchBuilder: "resource_search" -> FoundResources;
    start {
        /// The conditions. A resource has to meet all of them. CKAN refuses a field it doesn't know, and if you give
        /// several conditions on the same field, it takes only the last one.
        query: List<ResourceTerm>,
    }
    optional {
        /// The field to sort by, smallest value first. CKAN ignores a field it doesn't know.
        #[builder(into)]
        order_by: ResourceField,
        /// The most resources to return.
        limit: u32,
        /// How many resources to skip at the start.
        offset: u32,
    }
}
