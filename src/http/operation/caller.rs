//! Who sends an operation once its builder is complete.

use crate::{
    http::{
        FileStream,
        operation::{ArgumentName, Operation, Paged},
    },
    seal::Seal,
};

/// Who sends an operation once its builder is complete.
///
/// A client passes itself to the builders that its handles start, which is why they end with `send()`. The trait is
/// sealed: a client is the only caller.
///
/// So when a builder's signature names a type through its caller `C`, it's always one of these:
///
/// | In a signature | What it is |
/// |---|---|
/// | `C::Answer<V>` | `V`, and [`Answered<V>`] for a client from [`with_heads`] |
/// | `C::Error` | [`ClientError`], with the transport's error in it |
/// | `C::Pages<O>` | [`Pages`] |
///
/// [`Answered<V>`]: crate::http::Answered
/// [`with_heads`]: crate::client::Client::with_heads
/// [`ClientError`]: crate::client::ClientError
/// [`Pages`]: crate::client::Pages
pub trait Caller: Send + Sized {
    /// What you get back from a call whose result is `V`.
    ///
    /// A client returns `V` itself. A client from [`with_heads`](crate::client::Client::with_heads) returns an
    /// [`Answered<V>`](crate::http::Answered), which has the result, what CKAN sends along with it, and the head of the
    /// response.
    type Answer<V>;

    /// Why a call failed.
    ///
    /// It's a [`ClientError`](crate::client::ClientError), with the transport's error in it.
    type Error;

    /// A walk through the pages of a list.
    ///
    /// It's a [`Pages`](crate::client::Pages), which sends a call for each page.
    type Pages<O: Paged>;

    /// Sends the operation and reads the answer.
    #[doc(hidden)]
    fn call<O: Operation + Sync>(self, seal: Seal, operation: &O) -> impl Future<Output = Result<Self::Answer<O::Output>, Self::Error>> + Send;

    /// Starts a walk through the pages of the list that `operation` returns.
    #[doc(hidden)]
    fn pages<O: Paged>(self, seal: Seal, operation: O) -> Self::Pages<O>;
}

/// A [`Caller`] that can also send a file piece by piece.
///
/// That's a client whose transport is a [`StreamingTransport`](crate::client::StreamingTransport).
pub trait StreamingCaller: Caller {
    /// Sends the operation with `file` as the argument `argument`, and reads the answer.
    #[doc(hidden)]
    fn call_streaming<O: Operation + Sync>(
        self,
        seal: Seal,
        operation: &O,
        argument: ArgumentName,
        file: FileStream,
    ) -> impl Future<Output = Result<Self::Answer<O::Output>, Self::Error>> + Send;
}
