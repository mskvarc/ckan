//! The checksum of a file.

text_name! {
    /// The checksum of a resource's data, in whatever form its publisher wrote it. It's empty if there is none.
    ///
    /// ```
    /// use ckan::model::FileHash;
    ///
    /// let value = FileHash::from("d41d8cd98f00b204e9800998ecf8427e");
    /// assert_eq!(value.as_str(), "d41d8cd98f00b204e9800998ecf8427e");
    /// ```
    #[derive(Default)]
    FileHash
}
