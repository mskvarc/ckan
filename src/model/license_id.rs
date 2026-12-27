//! The id of a license.

text_name! {
    /// The id of a license, as `license_list` returns it, such as `cc-by`.
    ///
    /// ```
    /// use ckan::model::LicenseId;
    ///
    /// let value = LicenseId::from("cc-by");
    /// assert_eq!(value.as_str(), "cc-by");
    /// ```
    LicenseId
}
