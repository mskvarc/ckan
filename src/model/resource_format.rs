//! The format of a resource.

text_name! {
    /// The format of a resource's data, such as `CSV`.
    ///
    /// CKAN has its own spelling for the formats it knows, and takes any other text as it is.
    ///
    /// ```
    /// use ckan::model::ResourceFormat;
    ///
    /// let value = ResourceFormat::from("CSV");
    /// assert_eq!(value.as_str(), "CSV");
    /// ```
    #[derive(Default)]
    ResourceFormat
}
