//! The one thing the client needs from an HTTP library: to send a request and return the response.

use bytes::Bytes;
use http::{Request, Response};
use std::{error::Error, sync::Arc};

/// Sends HTTP requests.
///
/// The client builds every request and reads every response, so a transport only has to move them. Implement it to plug
/// in any HTTP library, or to stand in for a site in a test. The `reqwest` feature provides `ReqwestTransport`.
///
/// A transport must not follow redirects. Hand the redirect back like any other response and let the client decide what
/// may go to the new address: a transport that follows it by itself can carry your token to another site.
///
/// A request's body can hold a password, a response's body can hold a token, and `Debug` shows both. So if your
/// transport writes a log, leave the bodies out.
///
/// It's `Sync` because the client's futures borrow it, and they're `Send`.
///
/// # In a browser
///
/// The crate builds for `wasm32-unknown-unknown` without the `reqwest` feature, and you then bring your own transport.
/// The future of `send` has to be `Send` there too. What a browser gives you isn't, so wrap it, for example in the
/// `SendWrapper` of the `send_wrapper` crate. `fetch` follows redirects by default, so a transport built on it has to
/// ask for an error instead of a redirect.
///
/// ```
/// use bytes::Bytes;
/// use ckan::client::Transport;
/// use http::{Request, Response, StatusCode};
/// use std::convert::Infallible;
///
/// /// A site that's down for maintenance.
/// struct Maintenance;
///
/// impl Transport for Maintenance {
///     type Error = Infallible;
///
///     async fn send(&self, _: Request<Bytes>) -> Result<Response<Bytes>, Infallible> {
///         let mut response = Response::new(Bytes::from_static(b"Back soon"));
///         *response.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
///         Ok(response)
///     }
/// }
/// ```
pub trait Transport: Sync {
    /// Why no response was received.
    type Error: Error + Send + Sync + 'static;

    /// Sends `request` and returns the response, whatever its status.
    ///
    /// # Errors
    ///
    /// Returns [`Transport::Error`] when no response was received.
    fn send(&self, request: Request<Bytes>) -> impl Future<Output = Result<Response<Bytes>, Self::Error>> + Send;
}

// A borrowed transport sends the same way as the transport itself, so clients share its connections. No derive can
// forward a trait to a reference.
impl<T: Transport> Transport for &T {
    type Error = T::Error;

    fn send(&self, request: Request<Bytes>) -> impl Future<Output = Result<Response<Bytes>, Self::Error>> + Send {
        (**self).send(request)
    }
}

// A shared transport sends the same way as the transport inside it. No derive can forward a trait to a shared value.
impl<T: Transport + Send> Transport for Arc<T> {
    type Error = T::Error;

    fn send(&self, request: Request<Bytes>) -> impl Future<Output = Result<Response<Bytes>, Self::Error>> + Send {
        (**self).send(request)
    }
}
