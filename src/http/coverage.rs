//! How a site's release relates to the ones the crate is tested with.

/// How a site's release relates to the ones the crate is tested with, CKAN 2.10 to 2.12.
///
/// This doesn't decide what gets sent: calls go to any site, and an operation that needs a later release than the site
/// runs is refused either way. Use it if you want to warn about a portal the crate wasn't tested with.
///
/// The enum is exhaustive: there's nothing else to say about a release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Coverage {
    /// The crate is tested with this release.
    Tested,
    /// The release is older than the ones the crate is tested with.
    OlderThanTested,
    /// The release is newer than the ones the crate is tested with.
    NewerThanTested,
    /// The site's release isn't known.
    Unknown,
}
