//! `help_show`: the documentation of an action.

use crate::http::operation::ActionName;

operation! {
    /// Shows an action's documentation, as it's written in the action's code.
    ///
    /// Calls the `help_show` action, which is open to everyone. The result is `None` for an action without
    /// documentation, which can only be one from a plugin that doesn't come with CKAN. For an action the site doesn't
    /// have, the call fails with a `NotFound` error, so you can also use it to find out which actions there are. Before
    /// CKAN 2.12, the lines of the text are indented.
    ///
    /// ```
    /// use ckan::http::operation::HelpShow;
    ///
    /// let show = HelpShow::builder("package_search").build();
    /// # let _ = show;
    /// ```
    HelpShow, HelpShowBuilder: "help_show" -> Option<String>;
    start {
        /// The action.
        name: ActionName,
    }
}
