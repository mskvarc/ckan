//! `resource_view_clear`: removing all of a site's views.

operation! {
    /// Removes every view of every resource from the whole site.
    ///
    /// Calls the `resource_view_clear` action without a type, which only a sysadmin may do.
    /// [`ResourceViewClear`](crate::http::operation::ResourceViewClear) removes the views of a single type.
    ///
    /// ```
    /// use ckan::http::operation::ResourceViewClearAll;
    ///
    /// let clear = ResourceViewClearAll::builder().build();
    /// # let _ = clear;
    /// ```
    ResourceViewClearAll, ResourceViewClearAllBuilder: "resource_view_clear" -> ();
}
