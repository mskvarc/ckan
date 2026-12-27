//! What the client needs from an HTTP library to send and receive large files.

use crate::{client::Transport, http::RequestBody};
use bytes::Bytes;
use http::{Request, Response};
use http_body::Body;
use std::sync::Arc;

/// A [`Transport`] that also moves bodies piece by piece, so a large file is never in memory as a whole.
///
/// Implement it alongside [`Transport`] if your HTTP library can do it. A client can upload and download files over any
/// transport, but it only has `send_streaming()` and `stream()` over a streaming one, such as `ReqwestTransport`.
///
/// The rules for a transport apply here too: it must not follow redirects.
pub trait StreamingTransport: Transport {
    /// The body of a response, which you read as it arrives.
    type Body: Body<Data = Bytes, Error = Self::Error> + Send + 'static;

    /// Sends `request` and returns the response as soon as its head is there, whatever its status.
    ///
    /// # Errors
    ///
    /// Returns [`Transport::Error`] when no response was received.
    fn send_streaming(&self, request: Request<RequestBody>) -> impl Future<Output = Result<Response<Self::Body>, Self::Error>> + Send;
}

// A borrowed transport sends the same way as the transport itself. No derive can forward a trait to a reference.
impl<T: StreamingTransport> StreamingTransport for &T {
    type Body = T::Body;

    fn send_streaming(&self, request: Request<RequestBody>) -> impl Future<Output = Result<Response<Self::Body>, Self::Error>> + Send {
        (**self).send_streaming(request)
    }
}

// A shared transport sends the same way as the transport inside it. No derive can forward a trait to a shared value.
impl<T: StreamingTransport + Send> StreamingTransport for Arc<T> {
    type Body = T::Body;

    fn send_streaming(&self, request: Request<RequestBody>) -> impl Future<Output = Result<Response<Self::Body>, Self::Error>> + Send {
        (**self).send_streaming(request)
    }
}
