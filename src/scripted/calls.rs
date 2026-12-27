//! How often an expectation is called.

/// How many calls an expectation answers, and how many [`Script::verify`](crate::scripted::Script::verify) wants.
///
/// The enum is exhaustive: a call is made at least once, an exact number of times, or any number of times.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, derive_more::Display)]
pub enum Calls {
    /// Every call that matches, and there has to be at least one.
    #[default]
    #[display("at least once")]
    AtLeastOnce,
    /// The first calls that match, exactly this many. A later one goes to the next expectation it matches.
    #[display("{_0} times")]
    Exactly(u32),
    /// Every call that matches, even if there are none.
    #[display("any number of times")]
    Any,
}

impl Calls {
    /// Whether `taken` calls are what this asks for.
    pub(super) fn is_met_by(self, taken: u64) -> bool {
        match self {
            Self::AtLeastOnce => taken > 0,
            Self::Exactly(count) => taken == u64::from(count),
            Self::Any => true,
        }
    }

    /// Whether there's a call left after `taken` calls.
    pub(super) fn has_one_after(self, taken: u64) -> bool {
        match self {
            Self::AtLeastOnce | Self::Any => true,
            Self::Exactly(count) => taken < u64::from(count),
        }
    }
}
