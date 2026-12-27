//! `resource_view_clear`: removing all of a site's views of one type.

use crate::model::ViewType;
use serde::Serializer;

operation! {
    /// Removes every view of one type from the whole site.
    ///
    /// Calls the `resource_view_clear` action, which only a sysadmin may use. If you don't name a type, CKAN removes
    /// the views of all types, so that's a separate call,
    /// [`ResourceViewClearAll`](crate::http::operation::ResourceViewClearAll).
    ///
    /// ```
    /// use ckan::http::operation::ResourceViewClear;
    ///
    /// let clear = ResourceViewClear::builder("image_view").build();
    /// # let _ = clear;
    /// ```
    ResourceViewClear, ResourceViewClearBuilder: "resource_view_clear" -> ();
    start {
        /// The type.
        #[serde(rename = "view_types", serialize_with = "alone")]
        view_type: ViewType,
    }
}

/// Writes a type as a list of one.
fn alone<S: Serializer>(view_type: &ViewType, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_seq([view_type])
}
