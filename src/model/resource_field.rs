//! A field of a resource.

text_name! {
    /// The name of a field that resources are searched and sorted by, such as `format`.
    ///
    /// ```
    /// use ckan::model::ResourceField;
    ///
    /// let value = ResourceField::from("format");
    /// assert_eq!(value.as_str(), "format");
    /// ```
    ResourceField
}
