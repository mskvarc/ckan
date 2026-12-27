//! The CKAN version.

use std::{num::ParseIntError, str::FromStr};

/// A CKAN version: major, minor and patch.
///
/// Versions sort in the order of the releases. Parsing takes the text a site reports, so it accepts a version without a
/// patch number and ignores whatever follows the numbers: a pre-release such as `2.12.0b1` counts as `2.12.0`.
///
/// ```
/// use ckan::model::CkanVersion;
///
/// let version: CkanVersion = "2.11.3".parse()?;
/// assert_eq!(version, CkanVersion::new(2, 11, 3));
/// assert!(version < CkanVersion::new(2, 12, 0));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{major}.{minor}.{patch}")]
pub struct CkanVersion {
    /// The major version, such as the 2 in 2.11.3.
    major: u16,
    /// The minor version, such as the 11 in 2.11.3.
    minor: u16,
    /// The patch version, such as the 3 in 2.11.3.
    patch: u16,
}

/// Why a text isn't a CKAN version.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CkanVersionError {
    /// The text doesn't start with two numbers separated by a dot.
    #[error("a version starts with a major and a minor number, such as 2.11")]
    NoMinor,
    /// One of the numbers is too large for a version.
    #[error("a number of the version is too large")]
    Number(#[from] ParseIntError),
}

impl CkanVersion {
    /// Creates the version `major.minor.patch`.
    #[must_use]
    pub const fn new(major: u16, minor: u16, patch: u16) -> CkanVersion {
        CkanVersion { major, minor, patch }
    }

    /// The major version, such as the 2 in 2.11.3.
    #[must_use]
    pub const fn major(self) -> u16 {
        self.major
    }

    /// The minor version, such as the 11 in 2.11.3.
    #[must_use]
    pub const fn minor(self) -> u16 {
        self.minor
    }

    /// The patch version, such as the 3 in 2.11.3.
    #[must_use]
    pub const fn patch(self) -> u16 {
        self.patch
    }
}

/// Splits the number at the start of a text from the rest, or returns `None` if there isn't one.
fn leading_number(text: &str) -> Option<(&str, &str)> {
    let end = text.find(|character: char| !character.is_ascii_digit()).unwrap_or(text.len());
    (end > 0).then(|| text.split_at(end))
}

/// Splits off the number that follows a dot, the way [`leading_number`] does.
fn number_after_dot(text: &str) -> Option<(&str, &str)> {
    leading_number(text.strip_prefix('.')?)
}

// No derive can read a varying number of parts.
impl FromStr for CkanVersion {
    type Err = CkanVersionError;

    fn from_str(text: &str) -> Result<CkanVersion, CkanVersionError> {
        let (major, rest) = leading_number(text).ok_or(CkanVersionError::NoMinor)?;
        let (minor, rest) = number_after_dot(rest).ok_or(CkanVersionError::NoMinor)?;
        let patch = number_after_dot(rest).map_or(Ok(0), |(patch, _)| patch.parse())?;
        Ok(CkanVersion::new(major.parse()?, minor.parse()?, patch))
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{CkanVersion, CkanVersionError};

    fn parsed(text: &str) -> Option<CkanVersion> {
        text.parse().ok()
    }

    #[test]
    fn a_version_is_read_from_what_a_site_reports() {
        assert_eq!(parsed("2.10.11"), Some(CkanVersion::new(2, 10, 11)));
        assert_eq!(parsed("2.11"), Some(CkanVersion::new(2, 11, 0)));
        assert_eq!(parsed("2.13.0a0"), Some(CkanVersion::new(2, 13, 0)));
        assert_eq!(parsed("2.11.3-portal.7"), Some(CkanVersion::new(2, 11, 3)));
        assert_eq!(parsed("2.12b1"), Some(CkanVersion::new(2, 12, 0)));
    }

    #[test]
    fn a_text_that_starts_with_no_version_is_refused() {
        for text in ["", "2", "2.", "2.x", "v2.11.0", "main", " 2.11"] {
            assert_eq!(text.parse::<CkanVersion>(), Err(CkanVersionError::NoMinor), "{text:?}");
        }
        assert!(matches!("2.99999.0".parse::<CkanVersion>(), Err(CkanVersionError::Number(_))));
    }

    #[test]
    fn versions_are_ordered_by_number_and_not_by_text() {
        assert!(CkanVersion::new(2, 9, 11) < CkanVersion::new(2, 10, 0));
        assert!(CkanVersion::new(2, 10, 9) < CkanVersion::new(2, 10, 11));
        assert!(CkanVersion::new(2, 99, 0) < CkanVersion::new(3, 0, 0));
    }

    #[test]
    fn a_version_is_written_with_all_three_numbers() {
        assert_eq!(CkanVersion::new(2, 12, 0).to_string(), "2.12.0");
    }
}
