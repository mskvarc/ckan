//! `config_option_update`: changing a site's settings.

use crate::model::{ConfigOption, ConfigSettings, ConfigValue};
use indexmap::IndexMap;

operation! {
    /// Changes a site's settings while it's running, for everyone who uses it.
    ///
    /// Calls the `config_option_update` action, which only a sysadmin may use. If one of the settings can't be changed,
    /// CKAN changes none of them. The result has the new values of the settings that were changed, as the site stored
    /// them. `Debug` doesn't show any values, in the call or in the result, because a plugin can keep a password or a
    /// key in a setting.
    ///
    /// CKAN stores the value in its database, and from then on it takes priority over the configuration file. **No call
    /// takes it out again**. If you might want to undo a change, ask for the current value with `config_option_show`
    /// first, because undoing it means writing that value back.
    ///
    /// ```
    /// use ckan::http::operation::ConfigOptionUpdate;
    ///
    /// let update = ConfigOptionUpdate::builder()
    ///     .options([
    ///         ("ckan.site_title", "Open data"),
    ///         ("ckan.site_description", ""),
    ///     ])
    ///     .build();
    /// # let _ = update;
    /// ```
    ConfigOptionUpdate, ConfigOptionUpdateBuilder: "config_option_update" -> IndexMap<ConfigOption, Option<ConfigValue>>;
    optional {
        /// The settings with their new values. An empty text clears a setting, and for `ckan.site_logo` it removes the
        /// logo.
        #[builder(into)]
        #[serde(flatten)]
        options: ConfigSettings,
    }
    file {
        /// The site's logo, an image of at most 2 MB. It becomes the value of `ckan.site_logo`: the answer has the name
        /// the file was given, and `config_option_show` has its address.
        ///
        /// Needs CKAN 2.12. An older site refuses it, unless `ckan.upload.admin.types` or `ckan.upload.admin.mimetypes`
        /// in its configuration file allows images. The client doesn't send it to a site that's known to be older, so
        /// if your site is older but configured that way, use a client that doesn't know the release.
        #[since(2, 12, Refuses)]
        #[state(LogoUpload)]
        logo_upload,
    }
}
