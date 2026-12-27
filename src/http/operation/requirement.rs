//! What a call needs from the site it's sent to.

use crate::{
    http::operation::{ArgumentName, CallPart, SiteReaction},
    model::{CkanVersion, PluginName},
};

/// What a call needs from the site: a CKAN release, a plugin, both, or nothing.
///
/// An operation works it out from the arguments that are set, so the same action can need more when you give it an
/// argument from a later release. [`SiteProfile::check`](crate::http::SiteProfile::check) compares it with a site.
///
/// ```
/// use ckan::{
///     http::operation::{Requirement, SiteReaction},
///     model::CkanVersion,
/// };
///
/// // An action of the `datastore` plugin, called with an argument that CKAN 2.12 added and older sites refuse.
/// let next_page = Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Refuses)
///     .of_argument("include_next_page");
/// let requirement = Requirement::plugin("datastore", SiteReaction::Refuses).and(next_page);
/// assert_ne!(requirement, Requirement::any());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Requirement {
    /// Everything the call needs, in the order it's checked.
    needs: Vec<Need>,
}

/// One thing a call needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Need {
    /// The part of the call that needs it.
    pub(crate) part: CallPart,
    /// What it needs.
    pub(crate) needed: Needed,
    /// What a site without it does with the call.
    pub(crate) reaction: SiteReaction,
}

/// Something a site has or lacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Needed {
    /// This CKAN release, or a later one.
    Release(CkanVersion),
    /// Any release, as long as it's known which one.
    KnownRelease,
    /// This plugin.
    Plugin(PluginName),
}

impl Requirement {
    /// Nothing: every site has what the call needs.
    #[must_use]
    pub const fn any() -> Requirement {
        Requirement { needs: Vec::new() }
    }

    /// CKAN `version` or later, and what an older site does with the call.
    #[must_use]
    pub fn since(version: CkanVersion, older: SiteReaction) -> Requirement {
        Requirement::one(Needed::Release(version), older)
    }

    /// Any release, as long as it's known which one, for a call that has to be written differently for different
    /// releases.
    pub(crate) fn known_release() -> Requirement {
        Requirement::one(Needed::KnownRelease, SiteReaction::Misreads)
    }

    /// The plugin `name`, and what a site without it does with the call.
    ///
    /// A site always refuses an action of a plugin it doesn't have. It's different when a plugin adds an argument to
    /// one of CKAN's own actions: a site without the plugin usually ignores the argument.
    #[must_use]
    pub fn plugin(name: impl Into<PluginName>, without: SiteReaction) -> Requirement {
        Requirement::one(Needed::Plugin(name.into()), without)
    }

    /// Makes this a requirement of the argument `name` instead of the action, so that's what an error names.
    #[must_use]
    pub fn of_argument(mut self, name: impl Into<ArgumentName>) -> Requirement {
        let part = CallPart::Argument(name.into());
        for need in &mut self.needs {
            // Cloned because each need owns the part it belongs to.
            need.part = part.clone();
        }
        self
    }

    /// Combines this requirement with `other`, which can be `None` for an argument that isn't set.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::{Requirement, SiteReaction},
    ///     model::CkanVersion,
    /// };
    ///
    /// let limit: Option<u32> = None;
    /// let limited = limit.map(|_| {
    ///     Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads).of_argument("limit")
    /// });
    /// assert_eq!(Requirement::any().and(limited), Requirement::any());
    /// ```
    #[must_use]
    pub fn and(mut self, other: impl Into<Option<Requirement>>) -> Requirement {
        self.needs.extend(other.into().into_iter().flat_map(|other| other.needs));
        self
    }

    /// Everything the call needs, in the order it's checked.
    pub(crate) fn needs(&self) -> &[Need] {
        &self.needs
    }

    /// A requirement for one thing, needed by the action.
    fn one(needed: Needed, reaction: SiteReaction) -> Requirement {
        Requirement {
            needs: vec![Need {
                part: CallPart::Action,
                needed,
                reaction,
            }],
        }
    }
}
