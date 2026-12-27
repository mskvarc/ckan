//! The CKAN version, as a site writes it.

use crate::model::CkanVersion;

text_name! {
    /// The version a site reports, as the site writes it.
    ///
    /// It's kept as text because a portal can run a build with a version of its own.
    ///
    /// ```
    /// use ckan::model::{CkanVersion, ReportedVersion};
    ///
    /// let reported = ReportedVersion::from("2.12.0b1");
    /// assert_eq!(reported.version(), Some(CkanVersion::new(2, 12, 0)));
    /// assert_eq!(ReportedVersion::from("main").version(), None);
    /// ```
    ReportedVersion
}

impl ReportedVersion {
    /// Returns the version, or `None` if the text doesn't start with one.
    #[must_use]
    pub fn version(&self) -> Option<CkanVersion> {
        self.as_str().parse().ok()
    }
}
