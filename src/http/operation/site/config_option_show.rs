//! `config_option_show`: the value of a setting.

use crate::model::{ConfigOption, ConfigValue};

operation! {
    /// Shows the value of a setting that `config_option_update` can change.
    ///
    /// Calls the `config_option_show` action, which only a sysadmin may use. The result is `None` when the setting has
    /// no value. `Debug` doesn't show the value, because a plugin can keep a password or a key in a setting. For a
    /// setting that isn't in `config_option_list`, the call fails with a `Validation` error.
    ///
    /// ```
    /// use ckan::http::operation::ConfigOptionShow;
    ///
    /// let show = ConfigOptionShow::builder("ckan.site_title").build();
    /// # let _ = show;
    /// ```
    ConfigOptionShow, ConfigOptionShowBuilder: "config_option_show" -> Option<ConfigValue>;
    start {
        /// The setting.
        key: ConfigOption,
    }
}
