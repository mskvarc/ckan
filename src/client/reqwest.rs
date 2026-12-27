//! A [`Transport`] built on `reqwest`.

use crate::{
    client::{StreamingTransport, Transport},
    http::RequestBody,
};
use bytes::Bytes;
use http::{Request, Response};
use http_body::{Body, Frame, SizeHint};
use reqwest::redirect::Policy;
use std::{
    mem,
    pin::Pin,
    task::{Context, Poll},
    time::Duration,
};

/// What the default transport calls itself, because some portals have a firewall that refuses a request when it doesn't
/// say what sent it. The address is there for a portal's operator who wants to know.
const USER_AGENT: &str = concat!("ckan-rs/", env!("CARGO_PKG_VERSION"), " (https://crates.io/crates/ckan)");
/// How long the default transport waits for a connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the default transport waits for a call that's sent and answered whole. A portal's server usually gives up
/// after a minute, and a call that's abandoned before then can still be carried out.
const CALL_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// Why `reqwest` couldn't send a request or receive its response.
///
/// ```
/// use ckan::client::{ClientError, ReqwestError};
///
/// /// Whether you can repeat a call that changes something without the risk of making the change twice.
/// fn is_safe_to_repeat(error: &ClientError<ReqwestError>) -> bool {
///     matches!(error, ClientError::Transport(error) if error.is_connect())
/// }
/// ```
#[derive(Debug, thiserror::Error)]
#[error("the HTTP exchange failed")]
pub struct ReqwestError(#[from] reqwest::Error);

impl ReqwestError {
    /// Whether no connection was opened, which means the site never received the request.
    #[must_use]
    pub fn is_connect(&self) -> bool {
        self.0.is_connect()
    }

    /// Whether one of the transport's time limits ran out. Unless it [`is_connect`](Self::is_connect) too, the site may
    /// have carried out the call, or may still do it.
    #[must_use]
    pub fn is_timeout(&self) -> bool {
        self.0.is_timeout()
    }
}

/// Why a transport's `reqwest::Client` couldn't be built.
///
/// Either no TLS backend could be initialized, or the system's configuration couldn't be read, or one of the builder's
/// settings isn't valid.
#[derive(Debug, thiserror::Error)]
#[error("the reqwest client could not be built")]
pub struct ReqwestBuildError(#[source] reqwest::Error);

/// A transport that sends requests with a `reqwest::Client`.
///
/// The crate's `rustls` or `native-tls` feature picks the TLS backend. Without either, you can only reach `http`
/// addresses.
///
/// Connections are kept open and used again. The server in the CKAN container images closes them after each answer
/// without saying so, and a call that picks up a closed one fails with a transport error. A portal's proxy usually
/// hides this. For a site without a proxy, turn reuse off with `pool_max_idle_per_host(0)`.
///
/// ```
/// use ckan::client::ReqwestTransport;
/// use std::time::Duration;
///
/// let transport = ReqwestTransport::try_new(
///     reqwest::Client::builder()
///         .user_agent("catalogue-sync/1.0")
///         .timeout(Duration::from_secs(60)),
/// )?;
/// # let _ = transport;
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct ReqwestTransport {
    /// The underlying client, which pools connections.
    client: reqwest::Client,
    /// How long a request may take when it's sent and answered whole, or `None` to go by the client's own setting.
    call_timeout: Option<Duration>,
}

impl ReqwestTransport {
    /// Builds a transport with the settings of `builder`.
    ///
    /// It takes a builder and not a client because it has to turn off the redirects of `reqwest`, which would carry a
    /// token in any header other than `Authorization` to another site. The crate follows redirects itself.
    ///
    /// The transport adds the builder's `default_headers` to every request, even when a site redirects a download to
    /// another host. So don't put a header there that's meant for the site alone, such as the key to its gateway. Set
    /// that one with [`Client::with_header`](crate::client::Client::with_header), and it goes nowhere else.
    ///
    /// Your builder gets nothing from [`try_default`](Self::try_default): it has no time limit and no `User-Agent`
    /// unless you set them. Some portals refuse a request without a `User-Agent`.
    ///
    /// # Errors
    ///
    /// Returns [`ReqwestBuildError`] when the client can't be built.
    pub fn try_new(builder: reqwest::ClientBuilder) -> Result<ReqwestTransport, ReqwestBuildError> {
        let client = builder.redirect(Policy::none()).build().map_err(ReqwestBuildError)?;
        Ok(ReqwestTransport { client, call_timeout: None })
    }

    /// Builds a transport with settings that suit most portals.
    ///
    /// It gives up on connecting after 30 seconds and on a call after 5 minutes, which includes files held in memory. A
    /// file that is streamed, with `send_streaming()` or `stream()`, has no time limit once connected, because how long
    /// it takes depends on its size. The `User-Agent` names the crate and its version.
    ///
    /// If you need other settings, or want your program to give its own name, use [`try_new`](Self::try_new).
    ///
    /// # Errors
    ///
    /// Returns [`ReqwestBuildError`] when the client can't be built.
    pub fn try_default() -> Result<ReqwestTransport, ReqwestBuildError> {
        let builder = reqwest::Client::builder().user_agent(USER_AGENT).connect_timeout(CONNECT_TIMEOUT);
        Ok(ReqwestTransport {
            call_timeout: Some(CALL_TIMEOUT),
            ..ReqwestTransport::try_new(builder)?
        })
    }
}

impl Transport for ReqwestTransport {
    type Error = ReqwestError;

    async fn send(&self, request: Request<Bytes>) -> Result<Response<Bytes>, ReqwestError> {
        let mut request = reqwest::Request::try_from(request)?;
        *request.timeout_mut() = self.call_timeout;
        let mut response = self.client.execute(request).await?;
        let status = response.status();
        let version = response.version();
        let headers = mem::take(response.headers_mut());
        let extensions = mem::take(response.extensions_mut());
        let mut received = Response::new(response.bytes().await?);
        *received.status_mut() = status;
        *received.version_mut() = version;
        *received.headers_mut() = headers;
        *received.extensions_mut() = extensions;
        Ok(received)
    }
}

/// The body of a response that `reqwest` is receiving.
#[derive(Debug)]
pub struct ReqwestBody(reqwest::Body);

impl StreamingTransport for ReqwestTransport {
    type Body = ReqwestBody;

    async fn send_streaming(&self, request: Request<RequestBody>) -> Result<Response<ReqwestBody>, ReqwestError> {
        let request = reqwest::Request::try_from(request.map(reqwest::Body::wrap))?;
        let response = self.client.execute(request).await?;
        Ok(Response::from(response).map(ReqwestBody))
    }
}

impl Body for ReqwestBody {
    type Data = Bytes;
    type Error = ReqwestError;

    fn poll_frame(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Result<Frame<Bytes>, ReqwestError>>> {
        Pin::new(&mut self.0).poll_frame(context).map_err(ReqwestError)
    }

    fn is_end_stream(&self) -> bool {
        self.0.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.0.size_hint()
    }
}

#[cfg(test)]
mod tests {
    use crate::client::{ReqwestTransport, StreamingTransport, Transport, reqwest::CALL_TIMEOUT};
    use bytes::Bytes;
    use http::Request;
    use std::time::Duration;
    use tokio::{io::AsyncWriteExt, net::TcpListener};

    /// A request to `site`.
    fn request(site: &TcpListener) -> Request<Bytes> {
        let address = format!("http://{}", site.local_addr().unwrap());
        Request::post(address).body(Bytes::from_static(b"{}")).unwrap()
    }

    #[tokio::test]
    async fn a_call_is_given_up_after_its_limit_and_a_file_that_goes_piece_by_piece_is_not() {
        let default = ReqwestTransport::try_default().unwrap();
        assert_eq!(default.call_timeout, Some(CALL_TIMEOUT));
        let transport = ReqwestTransport {
            call_timeout: Some(Duration::from_millis(50)),
            ..default
        };

        let slow = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let streaming = request(&slow).map(Into::into);
        // Cloned because the request runs alongside the other one, over the same connections.
        let sender = transport.clone();
        let streamed = tokio::spawn(async move { sender.send_streaming(streaming).await.map(|response| response.status()) });
        let (mut connection, _) = slow.accept().await.unwrap();

        // The system opens the connection, but nobody answers. The other request waits longer than this one.
        let stuck = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let error = transport.send(request(&stuck)).await.unwrap_err();
        assert!(error.is_timeout() && !error.is_connect(), "{error:?}");

        connection.write_all(b"HTTP/1.1 204 No Content\r\n\r\n").await.unwrap();
        assert_eq!(streamed.await.unwrap().unwrap(), 204);
    }
}
