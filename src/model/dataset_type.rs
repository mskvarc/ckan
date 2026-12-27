//! The type of a dataset.

text_name! {
    /// The type of a dataset: `dataset`, or one that a plugin defines, such as `showcase` or `harvest`.
    ///
    /// ```
    /// use ckan::model::DatasetType;
    ///
    /// let value = DatasetType::from("dataset");
    /// assert_eq!(value.as_str(), "dataset");
    /// ```
    DatasetType
}
