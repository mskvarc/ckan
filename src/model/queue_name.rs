//! The name of a queue of background jobs.

text_name! {
    /// The name of a queue of background jobs. CKAN puts a job into `default` unless a plugin names another queue.
    ///
    /// ```
    /// use ckan::model::QueueName;
    ///
    /// let queue = QueueName::from("default");
    /// assert_eq!(queue.as_str(), "default");
    /// ```
    QueueName
}
