//! Where a site keeps its files.

text_name! {
    /// The name of a site's storage, such as `default`. The names come from the site's settings.
    ///
    /// ```
    /// use ckan::model::StorageName;
    ///
    /// let storage = StorageName::from("default");
    /// assert_eq!(storage.as_str(), "default");
    /// ```
    StorageName
}

text_name! {
    /// Where a file is in its storage. In most storages this looks like a path.
    ///
    /// ```
    /// use ckan::model::FileLocation;
    ///
    /// let location = FileLocation::from("2025/readings.csv");
    /// assert_eq!(location.as_str(), "2025/readings.csv");
    /// ```
    FileLocation
}

text_name! {
    /// How a storage computes a file's checksum, such as `md5`. It's empty when the storage has no checksum.
    ///
    /// ```
    /// use ckan::model::HashAlgorithm;
    ///
    /// let algorithm = HashAlgorithm::from("md5");
    /// assert_eq!(algorithm.as_str(), "md5");
    /// ```
    HashAlgorithm
}
