//! The name of an action.

text_name! {
    /// The name of an action, which is the last part of its address: `status_show` in `/api/3/action/status_show`.
    ///
    /// ```
    /// use ckan::http::operation::ActionName;
    ///
    /// const LIST: ActionName = ActionName::from_static("harvest_source_list");
    /// assert_eq!(LIST.as_str(), "harvest_source_list");
    /// ```
    ActionName
}

impl ActionName {
    /// Whether the name can go into an address as it is, with only letters, digits, `_` and `-`.
    pub(crate) fn is_addressable(&self) -> bool {
        let name = self.as_str();
        !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    }
}
