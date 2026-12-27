//! What's known about a site: its release and its plugins.

use crate::{
    http::{
        Coverage,
        Unsupported,
        operation::{
            Requirement,
            SiteReaction,
            requirement::{Need, Needed},
        },
    },
    model::{CkanVersion, PluginName, ReportedVersion, SiteStatus},
};
use std::collections::BTreeSet;

/// The first patch of the oldest release the crate is tested with.
const OLDEST_TESTED: CkanVersion = CkanVersion::new(2, 10, 0);
/// The first patch of the first release after the ones the crate is tested with.
const FIRST_UNTESTED: CkanVersion = CkanVersion::new(2, 13, 0);

/// What's known about a site: the CKAN release it runs and the plugins it has.
///
/// It decides which calls are sent. If the site is known to lack something a call needs, the call is refused before
/// it's sent. If nobody knows whether the site has it, what matters is what a site without it would do: a call that
/// such a site would refuse is sent, and one that it would misread is refused.
///
/// [`Client::detect`](crate::client::Client::detect) fills the profile from what the site says about itself. If a site
/// hides its release, you can set the profile by hand:
///
/// ```
/// use ckan::{http::SiteProfile, model::CkanVersion};
///
/// let profile = SiteProfile::builder()
///     .version(CkanVersion::new(2, 11, 3))
///     .plugins(["activity", "datastore"])
///     .build();
/// assert_eq!(profile.has_plugin("datastore"), Some(true));
/// assert_eq!(profile.has_plugin("harvest"), Some(false));
/// assert_eq!(SiteProfile::unknown().has_plugin("harvest"), None);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default, bon::Builder)]
pub struct SiteProfile {
    /// The release the site runs, if it's known.
    version: Option<CkanVersion>,
    /// Every plugin of the site, if they're known. A plugin that isn't among them is one the site doesn't have.
    #[builder(with = |plugins: impl IntoIterator<Item = impl Into<PluginName>>| plugins.into_iter().map(Into::into).collect())]
    plugins: Option<BTreeSet<PluginName>>,
}

impl SiteProfile {
    /// The profile of a site that nothing is known about.
    #[must_use]
    pub const fn unknown() -> SiteProfile {
        SiteProfile { version: None, plugins: None }
    }

    /// The release the site runs, or `None` if it isn't known.
    #[must_use]
    pub const fn version(&self) -> Option<CkanVersion> {
        self.version
    }

    /// The site's plugins, or `None` if they aren't known.
    #[must_use]
    pub const fn plugins(&self) -> Option<&BTreeSet<PluginName>> {
        self.plugins.as_ref()
    }

    /// Whether the site has the plugin `name`, or `None` if its plugins aren't known.
    #[must_use]
    pub fn has_plugin(&self, name: impl Into<PluginName>) -> Option<bool> {
        self.plugins.as_ref().map(|plugins| plugins.contains(&name.into()))
    }

    /// How the site's release relates to the ones the crate is tested with.
    ///
    /// ```
    /// use ckan::{
    ///     http::{Coverage, SiteProfile},
    ///     model::CkanVersion,
    /// };
    ///
    /// let profile = SiteProfile::builder()
    ///     .version(CkanVersion::new(2, 9, 11))
    ///     .build();
    /// assert_eq!(profile.coverage(), Coverage::OlderThanTested);
    /// ```
    #[must_use]
    pub fn coverage(&self) -> Coverage {
        match self.version {
            None => Coverage::Unknown,
            Some(version) if version < OLDEST_TESTED => Coverage::OlderThanTested,
            Some(version) if version < FIRST_UNTESTED => Coverage::Tested,
            Some(_) => Coverage::NewerThanTested,
        }
    }

    /// Checks whether a call that needs `requirement` can be sent to the site.
    ///
    /// ```
    /// use ckan::{
    ///     http::{
    ///         SiteProfile,
    ///         operation::{Requirement, SiteReaction},
    ///     },
    ///     model::CkanVersion,
    /// };
    ///
    /// let next_page = Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Refuses);
    /// let profile = SiteProfile::builder()
    ///     .version(CkanVersion::new(2, 11, 3))
    ///     .build();
    /// assert!(profile.check(&next_page).is_err());
    /// // A site that may be too old answers with a clear error, so the call is sent.
    /// assert!(SiteProfile::unknown().check(&next_page).is_ok());
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`] for the first thing the site lacks, or may lack and would then misread the call.
    pub fn check(&self, requirement: &Requirement) -> Result<(), Unsupported> {
        requirement.needs().iter().try_for_each(|need| self.check_need(need))
    }

    /// The profile of a site that answered `status`. Whatever the site doesn't say is taken from this profile.
    pub(crate) fn updated_from(&self, status: &SiteStatus) -> SiteProfile {
        let version = status.ckan_version.as_ref().and_then(ReportedVersion::version);
        // Cloned because the profile outlives the answer it's read from.
        let plugins = status.extensions.as_ref().map(|plugins| plugins.iter().cloned().collect());
        SiteProfile {
            version: version.or(self.version),
            // Cloned because this profile keeps its own.
            plugins: plugins.or_else(|| self.plugins.clone()),
        }
    }

    /// Checks one need.
    fn check_need(&self, need: &Need) -> Result<(), Unsupported> {
        // Cloned because the error outlives the requirement it's about.
        let part = || need.part.clone();
        match &need.needed {
            Needed::Release(needed) => match (self.version, need.reaction) {
                (Some(running), _) if running < *needed => Err(Unsupported::OlderRelease {
                    part: part(),
                    needed: *needed,
                    running,
                }),
                (None, SiteReaction::Misreads) => Err(Unsupported::UnknownRelease { part: part(), needed: *needed }),
                (Some(_), _) | (None, SiteReaction::Refuses) => Ok(()),
            },
            Needed::KnownRelease => match self.version {
                Some(_) => Ok(()),
                None => Err(Unsupported::UnknownSpelling { part: part() }),
            },
            Needed::Plugin(plugin) => {
                let known = self.plugins.as_ref().map(|plugins| plugins.contains(plugin));
                match (known, need.reaction) {
                    (Some(false), _) => Err(Unsupported::MissingPlugin {
                        part: part(),
                        plugin: plugin.clone(),
                    }),
                    (None, SiteReaction::Misreads) => Err(Unsupported::UnknownPlugins {
                        part: part(),
                        plugin: plugin.clone(),
                    }),
                    (Some(true), _) | (None, SiteReaction::Refuses) => Ok(()),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
