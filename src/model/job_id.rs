//! The id of a background job.

text_name! {
    /// The id of a background job, usually a UUID.
    ///
    /// ```
    /// use ckan::model::JobId;
    ///
    /// let id = JobId::from("4c63d8cf-573b-4f64-8fb4-a8eb7ca4d778");
    /// assert_eq!(id.as_str(), "4c63d8cf-573b-4f64-8fb4-a8eb7ca4d778");
    /// ```
    JobId
}
