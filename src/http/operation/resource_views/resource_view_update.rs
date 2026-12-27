//! `resource_view_update`: changing a view.

use crate::model::{OtherFields, RecordId, ResourceView};

operation! {
    /// Changes a view's title, description and configuration.
    ///
    /// Calls the `resource_view_update` action. You need to be allowed to edit the dataset. A title or a description
    /// you don't set stays as it is, but the view **loses the whole configuration** it had, so send all of it again.
    ///
    /// ```
    /// use ckan::http::operation::ResourceViewUpdate;
    ///
    /// let update = ResourceViewUpdate::builder("e5f6").title("All readings").build();
    /// # let _ = update;
    /// ```
    ResourceViewUpdate, ResourceViewUpdateBuilder: "resource_view_update" -> ResourceView;
    start {
        /// The view.
        id: RecordId,
    }
    optional {
        /// The title.
        #[builder(into)]
        title: String,
        /// The description, in Markdown.
        #[builder(into)]
        description: String,
        /// The configuration, replacing the one the view has. Each type of view has its own fields, and CKAN refuses
        /// any others.
        /// [`ResourceViewCreateBuilder::config`](crate::http::operation::builders::ResourceViewCreateBuilder::config)
        /// explains how rows are filtered.
        #[serde(flatten)]
        config: OtherFields,
    }
}
