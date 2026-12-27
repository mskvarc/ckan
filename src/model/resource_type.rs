//! The kind of resource.

text_name! {
    /// The kind of resource, such as `file`, `api` or `documentation`. It has no meaning to CKAN.
    ///
    /// ```
    /// use ckan::model::ResourceType;
    ///
    /// let value = ResourceType::from("api");
    /// assert_eq!(value.as_str(), "api");
    /// ```
    ResourceType
}
