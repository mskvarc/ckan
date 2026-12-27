//! Calls about the site itself.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        ActionName,
        ConfigOptionList,
        ConfigOptionShow,
        ConfigOptionUpdate,
        HelpShow,
        LicenseList,
        StatusShow,
        builders::{ConfigOptionListBuilder, ConfigOptionShowBuilder, ConfigOptionUpdateBuilder, HelpShowBuilder, LicenseListBuilder, StatusShowBuilder},
    },
    model::ConfigOption,
};

/// Calls about the site itself, from [`Client::site`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, Transport};
///
/// async fn title<T: Transport>(client: &Client<T>) -> Result<String> {
///     let status = client.site().status_show().send().await?;
///     Ok(status.site_title)
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Site<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Site<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Site<'c, T, M> {
        Site { client }
    }

    /// Shows what the site says about itself: `status_show`.
    pub fn status_show(&self) -> StatusShowBuilder<&'c Client<T, M>> {
        StatusShow::by(self.client)
    }

    /// Shows an action's documentation: `help_show`.
    pub fn help_show(&self, action: impl Into<ActionName>) -> HelpShowBuilder<&'c Client<T, M>> {
        HelpShow::by(self.client, action)
    }

    /// Lists the licences a dataset can have: `license_list`.
    pub fn license_list(&self) -> LicenseListBuilder<&'c Client<T, M>> {
        LicenseList::by(self.client)
    }

    /// Lists the names of the settings you can change: `config_option_list`. Sysadmins only.
    pub fn config_option_list(&self) -> ConfigOptionListBuilder<&'c Client<T, M>> {
        ConfigOptionList::by(self.client)
    }

    /// Shows a setting's value: `config_option_show`. Sysadmins only, and the value can be a secret.
    pub fn config_option_show(&self, option: impl Into<ConfigOption>) -> ConfigOptionShowBuilder<&'c Client<T, M>> {
        ConfigOptionShow::by(self.client, option)
    }

    /// Changes settings, or the logo, for everyone who uses the site: `config_option_update`. Sysadmins only.
    ///
    /// No call undoes this, so ask for the old values first.
    pub fn config_option_update(&self) -> ConfigOptionUpdateBuilder<&'c Client<T, M>> {
        ConfigOptionUpdate::by(self.client)
    }
}
