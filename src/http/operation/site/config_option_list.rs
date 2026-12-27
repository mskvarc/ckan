//! `config_option_list`: the settings you can change.

use crate::model::ConfigOption;

operation! {
    /// Lists the names of the settings that `config_option_update` can change while the site is running.
    ///
    /// Calls the `config_option_list` action, which only a sysadmin may use. CKAN has a few of these settings, such as
    /// the site's title and logo, and a plugin can add its own. The list also has `logo_upload` and
    /// `clear_logo_upload`, which aren't settings but arguments of `config_option_update`.
    ///
    /// ```
    /// use ckan::http::operation::ConfigOptionList;
    ///
    /// let list = ConfigOptionList::builder().build();
    /// # let _ = list;
    /// ```
    ConfigOptionList, ConfigOptionListBuilder: "config_option_list" -> Vec<ConfigOption>;
}
