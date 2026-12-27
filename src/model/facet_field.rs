//! A field that datasets are counted by.

text_name! {
    /// The name of a search index field that datasets are counted by, such as `organization` or `res_format`.
    ///
    /// ```
    /// use ckan::model::FacetField;
    ///
    /// let value = FacetField::from("res_format");
    /// assert_eq!(value.as_str(), "res_format");
    /// ```
    FacetField
}
