//! The type of a resource view.

text_name! {
    /// The type of a resource view, which is the name of the plugin that draws it, such as `text_view`.
    ///
    /// ```
    /// use ckan::model::ViewType;
    ///
    /// let value = ViewType::from("text_view");
    /// assert_eq!(value.as_str(), "text_view");
    /// ```
    ViewType
}
