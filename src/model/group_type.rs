//! The type of a group or an organization.

text_name! {
    /// The type of a group or an organization: `group`, `organization`, or one that a plugin defines.
    ///
    /// ```
    /// use ckan::model::GroupType;
    ///
    /// let value = GroupType::from("organization");
    /// assert_eq!(value.as_str(), "organization");
    /// ```
    GroupType
}
