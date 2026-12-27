//! `resource_view_create`: a new view of a resource.

use crate::model::{OtherFields, RecordId, ResourceView, ViewType};

operation! {
    /// Adds a view to a resource, after the ones it has.
    ///
    /// Calls the `resource_view_create` action. You need to be allowed to edit the dataset, and the view type's plugin
    /// has to be turned on.
    ///
    /// ```
    /// use ckan::{http::operation::ResourceViewCreate, model::OtherFields};
    ///
    /// let create = ResourceViewCreate::builder("a1b2")
    ///     .title("All readings")
    ///     .view_type("datatables_view")
    ///     .config(OtherFields::default().with("responsive", true))
    ///     .build();
    /// # let _ = create;
    /// ```
    ResourceViewCreate, ResourceViewCreateBuilder: "resource_view_create" -> ResourceView;
    start {
        /// The resource.
        resource_id: RecordId,
    }
    required {
        /// The title.
        #[builder(into)]
        title: String,
        /// The type.
        #[builder(into)]
        view_type: ViewType,
    }
    optional {
        /// The description, in Markdown.
        #[builder(into)]
        description: String,
        /// The id. CKAN chooses one if you don't set it. Setting it needs CKAN 2.11 and a sysadmin.
        #[since(2, 11, Refuses)]
        #[builder(into)]
        id: RecordId,
        /// The view's configuration. Each type has its own fields, and CKAN refuses any others.
        ///
        /// A type whose rows can be filtered takes the lists `filter_fields` and `filter_values`, which go together
        /// item by item. If only one of them is there, CKAN fails with an `Internal` error.
        #[serde(flatten)]
        config: OtherFields,
    }
}
