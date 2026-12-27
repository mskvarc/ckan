//! What a site says about itself.

use crate::model::{Locale, OtherFields, PluginName, ReportedVersion};
use serde::Deserialize;
use url::Url;

/// What a site says about itself: its title and address, and its plugins and version unless it hides them.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct SiteStatus {
    /// The portal's title.
    pub site_title: String,
    /// The line below the title, often empty.
    pub site_description: String,
    /// The site's address according to its own settings, without the path it may be mounted at.
    pub site_url: Url,
    /// The address CKAN mails its errors to. It's `None` or empty when the site has none.
    pub error_emails_to: Option<String>,
    /// The language of the site when a visitor doesn't choose one.
    pub locale_default: Locale,
    /// The plugins that are turned on, in the order CKAN loads them, or `None` when the site hides them. CKAN itself
    /// always sends them, but a portal can leave them out.
    pub extensions: Option<Vec<PluginName>>,
    /// The CKAN version, or `None` when the site hides it. A sysadmin sees it on every site.
    pub ckan_version: Option<ReportedVersion>,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}

#[cfg(test)]
mod tests {
    use crate::model::{PluginName, RawJson, ReportedVersion, SiteStatus};
    use serde::Deserialize;

    fn status(members: &str) -> SiteStatus {
        let text = format!(
            r#"{{"site_title": "Open data", "site_description": "", "site_url": "https://data.example.org",
                "locale_default": "en"{members}}}"#
        );
        text.parse::<RawJson>().unwrap().read().unwrap()
    }

    #[test]
    fn a_missing_and_a_null_field_are_none() {
        assert_eq!(status("").error_emails_to, None);
        assert_eq!(status(r#", "error_emails_to": null"#).error_emails_to, None);
        assert_eq!(status("").ckan_version, None);
        assert_eq!(status("").extensions, None);
        assert_eq!(status(r#", "extensions": null"#).extensions, None);
        assert!(status("").other.is_empty());
    }

    #[test]
    fn a_site_without_plugins_is_not_one_that_hides_them() {
        assert_eq!(status(r#", "extensions": []"#).extensions, Some(Vec::new()));
        assert_eq!(status(r#", "extensions": ["activity"]"#).extensions, Some(vec![PluginName::from("activity")]));
    }

    #[test]
    fn a_version_the_crate_cannot_read_is_kept_as_the_site_writes_it() {
        let version = status(r#", "ckan_version": "our-fork""#).ckan_version.unwrap();
        assert_eq!(version, ReportedVersion::from("our-fork"));
        assert_eq!(version.version(), None);
    }

    #[test]
    fn unknown_fields_are_kept_in_order() {
        let status = status(r#", "zeta": null, "ckan_version": "2.11.3", "alpha": {"b": 1, "a": [true]}, "beta": "x""#);
        assert_eq!(status.other.names().collect::<Vec<_>>(), ["zeta", "alpha", "beta"]);
        assert_eq!(status.other.to_string(), r#"{"zeta":null,"alpha":{"b":1,"a":[true]},"beta":"x"}"#);
    }

    #[test]
    fn a_caller_reads_the_fields_of_a_plugin_into_a_type_of_its_own() {
        #[derive(Debug, PartialEq, Deserialize)]
        struct Contact {
            contact_email: String,
        }
        let status = status(r#", "contact_email": "data@example.org", "read_only": false"#);
        let contact: Contact = status.other.read().unwrap();
        assert_eq!(contact.contact_email, "data@example.org");
        assert!(status.other.read::<Vec<u8>>().is_err());
    }
}
