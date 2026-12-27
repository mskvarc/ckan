//! Reads a field that a site can leave empty in two ways.

use serde::{Deserialize, Deserializer};

/// Reads `null` as the type's default: an empty text, or whatever CKAN itself takes `null` to mean.
///
/// This is for fields where CKAN treats `null` and the default alike, so telling them apart would help nobody. The
/// field also needs `#[serde(default)]`, because CKAN leaves some of them out instead of writing `null`.
pub(super) fn null_as_default<'de, T: Deserialize<'de> + Default, D: Deserializer<'de>>(json: D) -> Result<T, D::Error> {
    Option::deserialize(json).map(Option::unwrap_or_default)
}
