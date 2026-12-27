//! The id of a record.

text_name! {
    /// The id CKAN gives to a record: a dataset, a resource, an organization, a user or anything else.
    ///
    /// It's a UUID unless a sysadmin chose another one, which CKAN 2.10 allows.
    ///
    /// ```
    /// use ckan::model::RecordId;
    ///
    /// let id = RecordId::from("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4");
    /// assert_eq!(id.as_str(), "1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4");
    /// ```
    RecordId
}
