//! The name of a CKAN plugin.

text_name! {
    /// The name of a plugin, as a site lists it in its `ckan.plugins` setting.
    ///
    /// ```
    /// use ckan::model::PluginName;
    ///
    /// let harvest = PluginName::from("harvest");
    /// assert_eq!(harvest.as_str(), "harvest");
    /// ```
    PluginName
}
