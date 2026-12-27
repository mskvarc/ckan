//! What a site does with a call that needs something it lacks.

/// What a site that lacks something does with a call that needs it.
///
/// This decides what happens to a call when nobody knows whether the site has what it needs.
///
/// The enum is `#[non_exhaustive]` because later CKAN releases can react in a way that needs its own rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SiteReaction {
    /// The site answers with an error that says what it doesn't know. Nothing is lost by asking.
    Refuses,
    /// The site ignores the argument, reads it as something else, or fails without saying why. You'd take its answer
    /// for one to the question you asked, so the call is only sent to a site that's known to have what it needs.
    Misreads,
}
