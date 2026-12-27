//! What plugins keep with a user.

use crate::model::OtherFields;
use serde::{Deserialize, Serialize};

/// Data that plugins keep with a user, by plugin name.
///
/// CKAN shows it only to sysadmins, not even to the user, because a plugin can keep a secret there. `Debug` shows a
/// placeholder instead.
///
/// ```
/// use ckan::model::{OtherFields, PluginExtras};
///
/// let extras = PluginExtras::from(OtherFields::default().with("two_factor", "a1b2"));
/// assert_eq!(format!("{extras:?}"), "PluginExtras([redacted])");
/// assert_eq!(extras.expose().to_string(), r#"{"two_factor":"a1b2"}"#);
/// ```
#[derive(Clone, PartialEq, Eq, Hash, Default, derive_more::Debug, Serialize, Deserialize)]
#[debug("PluginExtras([redacted])")]
#[serde(transparent)]
pub struct PluginExtras(OtherFields);

impl PluginExtras {
    /// Returns the data without its protection.
    #[must_use]
    pub const fn expose(&self) -> &OtherFields {
        &self.0
    }
}

// Written by hand because nothing else uses the library feature that has this derive.
impl From<OtherFields> for PluginExtras {
    fn from(fields: OtherFields) -> PluginExtras {
        PluginExtras(fields)
    }
}
