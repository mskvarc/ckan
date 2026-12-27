//! What a client's calls return: the result alone, or the result with everything that came with it.

use crate::{http::Answered, seal::Seal};
use std::fmt::Debug;

/// The private supertrait that lets only this crate implement `Answering`.
mod sealed {
    /// Seals [`Answering`](super::Answering), because the modes are up to the crate.
    pub trait Sealed {}
}

/// What a client's calls return.
///
/// [`ResultOnly`], the default, returns the result alone. [`WithHead`], from
/// [`Client::with_heads`](crate::client::Client::with_heads), returns an [`Answered`]: the result, what CKAN sends
/// along with it, and the head of the response.
///
/// The trait is sealed, so these are the only modes there are.
pub trait Answering: sealed::Sealed + Debug + Clone + Copy + Default + Send + Sync + 'static {
    /// What a call returns when its result is `V`.
    type Answer<V>;

    /// Turns `answered` into what the call returns.
    #[doc(hidden)]
    fn answer<V>(seal: Seal, answered: Answered<V>) -> Self::Answer<V>;
}

/// The default mode: a call returns its result alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ResultOnly;

/// A call returns an [`Answered`]: its result, what CKAN sends along with it, and the head of the response.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct WithHead;

impl sealed::Sealed for ResultOnly {}
impl sealed::Sealed for WithHead {}

impl Answering for ResultOnly {
    type Answer<V> = V;

    fn answer<V>(_: Seal, answered: Answered<V>) -> V {
        answered.result
    }
}

impl Answering for WithHead {
    type Answer<V> = Answered<V>;

    fn answer<V>(_: Seal, answered: Answered<V>) -> Answered<V> {
        answered
    }
}
