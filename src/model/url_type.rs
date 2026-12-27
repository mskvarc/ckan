//! Who keeps the data of a resource.

text_name! {
    /// Who keeps the data behind a resource's address.
    ///
    /// It's `upload` for a file uploaded to the site and `datastore` for a table. Plugins have values of their own, and
    /// a link has none.
    ///
    /// ```
    /// use ckan::model::UrlType;
    ///
    /// let value = UrlType::from("upload");
    /// assert_eq!(value.as_str(), "upload");
    /// ```
    UrlType
}
