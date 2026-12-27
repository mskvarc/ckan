//! Why a call isn't sent to a site.

use crate::{
    http::operation::CallPart,
    model::{CkanVersion, PluginName},
};

/// The site lacks something the call needs, or may lack it and would then misread the call.
///
/// Nothing was sent. If the site's release or plugins aren't known, [`Client::detect`](crate::client::Client::detect)
/// asks the site for them. A site can hide its release from everyone but sysadmins. If you know the release, you can
/// set it with a [`SiteProfile`](crate::http::SiteProfile).
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum Unsupported {
    /// The site runs a release that's too old.
    #[error("{part} needs CKAN {needed}, and the site runs {running}")]
    OlderRelease {
        /// The part of the call that needs the release.
        part: CallPart,
        /// The first release that has it.
        needed: CkanVersion,
        /// The site's release.
        running: CkanVersion,
    },
    /// The site's release isn't known, and one that's too old would misread the call.
    #[error("{part} needs CKAN {needed}, an older site misreads it, and the release of the site is not known")]
    UnknownRelease {
        /// The part of the call that needs the release.
        part: CallPart,
        /// The first release that has it.
        needed: CkanVersion,
    },
    /// The site's release isn't known, and different releases want the call written in different ways.
    #[error("{part} is written differently for each release, and the release of the site is not known")]
    UnknownSpelling {
        /// The part of the call that releases read differently.
        part: CallPart,
    },
    /// The site doesn't have the plugin.
    #[error("{part} needs the plugin `{plugin}`, which the site does not have")]
    MissingPlugin {
        /// The part of the call that needs the plugin.
        part: CallPart,
        /// The plugin.
        plugin: PluginName,
    },
    /// The site's plugins aren't known, and a site without this one would misread the call.
    #[error("{part} needs the plugin `{plugin}`, a site without it misreads it, and the plugins of the site are not known")]
    UnknownPlugins {
        /// The part of the call that needs the plugin.
        part: CallPart,
        /// The plugin.
        plugin: PluginName,
    },
}
