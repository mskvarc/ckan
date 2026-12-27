//! The site settings that can be changed while the site runs.

use crate::model::RawJson;
use serde::{Deserialize, Serialize, Serializer};

text_name! {
    /// The name of a site setting, such as `ckan.site_title`.
    ///
    /// ```
    /// use ckan::model::ConfigOption;
    ///
    /// let option = ConfigOption::from("ckan.site_title");
    /// assert_eq!(option.as_str(), "ckan.site_title");
    /// ```
    ConfigOption
}

/// The value of a site setting. `Debug` doesn't show it, because a plugin can keep a password or a key in one.
///
/// It's a text, because that's how CKAN stores every setting. If a site returns one as a number, a yes or no, or a
/// list, you get the JSON of that, such as `1` or `true`.
///
/// ```
/// use ckan::model::ConfigValue;
///
/// let key = ConfigValue::from("a1b2");
/// assert_eq!(format!("{key:?}"), "ConfigValue([redacted])");
/// assert_eq!(key.expose(), "a1b2");
/// ```
#[derive(Clone, PartialEq, Eq, Hash, derive_more::Debug, Serialize, Deserialize)]
#[debug("ConfigValue([redacted])")]
#[serde(from = "RawJson", into = "String")]
pub struct ConfigValue(String);

impl ConfigValue {
    /// Returns the value without its protection.
    #[must_use]
    pub const fn expose(&self) -> &str {
        self.0.as_str()
    }
}

// There's no derive for this: the conversion copies the text.
impl From<&str> for ConfigValue {
    fn from(text: &str) -> ConfigValue {
        ConfigValue(text.to_owned())
    }
}

// There's no derive for this: the conversion moves the text.
impl From<String> for ConfigValue {
    fn from(text: String) -> ConfigValue {
        ConfigValue(text)
    }
}

// No derive can take the text back out.
impl From<ConfigValue> for String {
    fn from(value: ConfigValue) -> String {
        value.0
    }
}

// No derive can tell a text from any other JSON.
impl From<RawJson> for ConfigValue {
    fn from(json: RawJson) -> ConfigValue {
        let written = json.to_string();
        ConfigValue(json.read().unwrap_or(written))
    }
}

/// Settings with their new values, made from anything that iterates over pairs of the two.
///
/// ```
/// use ckan::model::ConfigSettings;
///
/// let settings = ConfigSettings::from([("ckan.site_title", "Open data")]);
/// assert_eq!(
///     serde_json::to_string(&settings)?,
///     r#"{"ckan.site_title":"Open data"}"#
/// );
/// assert!(!format!("{settings:?}").contains("Open data"));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConfigSettings(Vec<(ConfigOption, ConfigValue)>);

// No derive can make settings from pairs.
impl<I: IntoIterator<Item = (O, V)>, O: Into<ConfigOption>, V: Into<ConfigValue>> From<I> for ConfigSettings {
    fn from(settings: I) -> ConfigSettings {
        ConfigSettings(settings.into_iter().map(|(option, value)| (option.into(), value.into())).collect())
    }
}

// No derive can write a list of pairs as an object. We leave a setting in twice if it was given twice, so that the call
// is refused.
impl Serialize for ConfigSettings {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(option, value)| (option, value)))
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{ConfigValue, RawJson};

    #[test]
    fn a_value_that_is_no_text_is_its_json() {
        let read = |json: &str| json.parse::<RawJson>().unwrap().read_exactly::<ConfigValue>().unwrap();
        assert_eq!(read(r#""1""#).expose(), "1");
        assert_eq!(read(r#""say \"hello\"""#).expose(), "say \"hello\"");
        assert_eq!(read("1").expose(), "1");
        assert_eq!(read("true").expose(), "true");
        assert_eq!(read(r#"["a", 1.50]"#).expose(), r#"["a",1.50]"#);
    }

    #[test]
    fn a_value_is_written_as_a_text() {
        assert_eq!(serde_json::to_string(&ConfigValue::from("true")).unwrap(), r#""true""#);
    }
}
