//! The name of an argument of an action.

text_name! {
    /// The name of an argument of an action, such as `include_next_page`.
    ///
    /// ```
    /// use ckan::http::operation::ArgumentName;
    ///
    /// let argument = ArgumentName::from("include_next_page");
    /// assert_eq!(argument.as_str(), "include_next_page");
    /// ```
    ArgumentName
}
