//! The licenses a site offers for its datasets.

use crate::model::{LicenseId, OtherFields, RawJson};
use serde::{Deserialize, Deserializer};

/// A license that a dataset on the site can have.
///
/// CKAN comes with a list of licenses, but a site can use a file of its own instead. That's why everything except the
/// id can be missing, and why the fields of that file that CKAN doesn't know are in [`other`](Self::other). CKAN itself
/// doesn't work with a license that has no id.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[non_exhaustive]
pub struct License {
    /// The id, which is what a dataset has as its license.
    pub id: LicenseId,
    /// The title, in the site's language.
    pub title: Option<String>,
    /// The address of the license's text. CKAN writes an empty text when it doesn't know one.
    pub url: Option<String>,
    /// The family of licenses it belongs to, often empty.
    pub family: Option<String>,
    /// Who maintains the license, often empty.
    pub maintainer: Option<String>,
    /// Whether the license is still in use. It's `active` for every license that CKAN comes with.
    pub status: Option<String>,
    /// Whether this isn't a particular license, but says something about one, such as that it's open.
    #[serde(default, deserialize_with = "yes_or_no")]
    pub is_generic: Option<bool>,
    /// Whether the license conforms to the Open Definition, or `None` if the site's file doesn't say.
    #[serde(default, deserialize_with = "conformance")]
    pub od_conformance: Option<LicenseConformance>,
    /// Whether the license conforms to the Open Source Definition, or `None` if the site's file doesn't say.
    #[serde(default, deserialize_with = "conformance")]
    pub osd_conformance: Option<LicenseConformance>,
    /// Whether the license is meant for content, such as texts and pictures.
    #[serde(default, deserialize_with = "yes_or_no")]
    pub domain_content: Option<bool>,
    /// Whether the license is meant for data.
    #[serde(default, deserialize_with = "yes_or_no")]
    pub domain_data: Option<bool>,
    /// Whether the license is meant for software.
    #[serde(default, deserialize_with = "yes_or_no")]
    pub domain_software: Option<bool>,
    /// The other fields in the site's file.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// Whether a license conforms to a definition of openness.
///
/// The enum is `#[non_exhaustive]` because a site's file can say anything, and whatever else it says ends up in
/// [`Other`](Self::Other).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LicenseConformance {
    /// It does. CKAN considers a dataset open when its license conforms to one of the two definitions.
    Approved,
    /// Nobody has decided.
    NotReviewed,
    /// Anything else, as the site has it.
    Other(String),
}

// There's no derive for this: any text in the file becomes one of the variants.
impl From<String> for LicenseConformance {
    fn from(text: String) -> LicenseConformance {
        match text.as_str() {
            "approved" => LicenseConformance::Approved,
            "not reviewed" => LicenseConformance::NotReviewed,
            _ => LicenseConformance::Other(text),
        }
    }
}

/// Reads a yes or no. CKAN's own list has these as the texts `True` and `False`, while many sites' files have booleans.
/// Anything else means the file doesn't say.
fn yes_or_no<'de, D: Deserializer<'de>>(json: D) -> Result<Option<bool>, D::Error> {
    Ok(match RawJson::deserialize(json)?.to_string().trim_matches('"') {
        word if word.eq_ignore_ascii_case("true") => Some(true),
        word if word.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    })
}

/// Reads a conformance. CKAN writes `false` when the site's file has none.
fn conformance<'de, D: Deserializer<'de>>(json: D) -> Result<Option<LicenseConformance>, D::Error> {
    Ok(RawJson::deserialize(json)?.read::<String>().ok().map(LicenseConformance::from))
}

#[cfg(test)]
mod tests {
    use crate::model::{License, LicenseConformance, RawJson};

    fn read(text: &str) -> License {
        text.parse::<RawJson>().unwrap().read_exactly().unwrap()
    }

    #[test]
    fn a_yes_or_no_is_a_boolean_or_a_text() {
        let license = read(r#"{"id": "a", "is_generic": "True", "domain_data": true, "domain_content": "false", "domain_software": false}"#);
        assert_eq!((license.is_generic, license.domain_data), (Some(true), Some(true)));
        assert_eq!((license.domain_content, license.domain_software), (Some(false), Some(false)));
        for unclear in [r#""""#, "null", "1.5", r#"{"a": true}"#, r#""maybe""#] {
            assert_eq!(read(&format!(r#"{{"id": "a", "is_generic": {unclear}}}"#)).is_generic, None, "{unclear}");
        }
    }

    #[test]
    fn a_conformance_is_a_text_and_anything_else_is_none() {
        let of = |json: &str| read(&format!(r#"{{"id": "a", "od_conformance": {json}}}"#)).od_conformance;
        assert_eq!(of(r#""approved""#), Some(LicenseConformance::Approved));
        assert_eq!(of(r#""not reviewed""#), Some(LicenseConformance::NotReviewed));
        assert_eq!(of(r#""rejected""#), Some(LicenseConformance::Other("rejected".to_owned())));
        assert_eq!((of("false"), of("null"), of("true")), (None, None, None));
    }

    #[test]
    fn a_license_with_an_id_alone_is_one() {
        let license = read(r#"{"id": "a", "title_fr": "Licence", "since": 1.50}"#);
        assert_eq!((license.title, license.url, license.status, license.od_conformance), (None, None, None, None));
        assert_eq!(license.other.to_string(), r#"{"title_fr":"Licence","since":1.50}"#);
    }
}
