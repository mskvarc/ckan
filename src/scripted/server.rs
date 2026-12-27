//! A script on a socket.

use crate::{
    http::ApiEndpoint,
    scripted::{Script, ServerError},
};
use bytes::Bytes;
use http::{Request, Response};
use http_body_util::{BodyExt, Full};
use hyper::{body::Incoming, server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use std::{
    future::poll_fn,
    io::{self, ErrorKind},
    net::{SocketAddr, TcpListener},
    sync::Arc,
    task::{Context, Poll},
};
use tokio::{
    net::{TcpListener as TokioListener, TcpStream},
    task::JoinSet,
};
use url::Url;

/// A [`Script`] on a socket, for a client in another process or over another HTTP library.
///
/// The server speaks HTTP/1.1 without TLS. It holds each request in memory as a whole, so it's meant for tests, not for
/// large files.
///
/// ```
/// # #[cfg(feature = "reqwest")]
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> anyhow::Result<()> {
/// use ckan::{
///     client::{Client, ReqwestTransport},
///     http::operation::PackageDelete,
///     scripted::{Answer, Expectation, Script, Server},
/// };
/// use std::{net::Ipv4Addr, sync::Arc};
///
/// let server = Server::bind((Ipv4Addr::LOCALHOST, 0).into())?;
/// let site = server.endpoint()?;
/// let delete = PackageDelete::builder("air-quality-2025").build();
/// let script = Script::builder()
///     .endpoint(site.clone())
///     .expectation(Expectation::of(&delete).answer(Answer::done()))
///     .build()?;
/// let script = Arc::new(script);
/// let serving = tokio::spawn(server.serve(Arc::clone(&script)));
///
/// let client = Client::builder()
///     .base_url(site.base_url().clone())
///     .transport(ReqwestTransport::try_default()?)
///     .build()?;
/// client.datasets().delete("air-quality-2025").send().await?;
/// script.verify()?;
/// serving.abort();
/// # Ok(())
/// # }
/// # #[cfg(not(feature = "reqwest"))]
/// # fn main() {}
/// ```
#[derive(Debug)]
pub struct Server {
    /// The socket, already listening.
    listener: TcpListener,
    /// Its address.
    address: SocketAddr,
}

impl Server {
    /// Listens on `address`. With port 0, the system picks a free one.
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::Bind`] when it can't listen on the address.
    pub fn bind(address: SocketAddr) -> Result<Server, ServerError> {
        let bound = || -> io::Result<Server> {
            let listener = TcpListener::bind(address)?;
            listener.set_nonblocking(true)?;
            let address = listener.local_addr()?;
            Ok(Server { listener, address })
        };
        bound().map_err(|source| ServerError::Bind { address, source })
    }

    /// The address the server listens on.
    #[must_use]
    pub const fn address(&self) -> SocketAddr {
        self.address
    }

    /// Returns the site at the server's root, with nothing known about it. Your script answers as this site, and your
    /// client sends to it.
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::Address`] when the address can't be part of a site's address.
    pub fn endpoint(&self) -> Result<ApiEndpoint, ServerError> {
        let address = self.address;
        let url = Url::parse(&format!("http://{address}")).map_err(|source| ServerError::Address { address, source })?;
        Ok(ApiEndpoint::builder().base_url(url).build()?)
    }

    /// Answers every request as `script` says, until you drop the future, which closes every connection.
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::Accept`] when the server can't take any more connections.
    ///
    /// # Panics
    ///
    /// Panics when it's polled outside a Tokio runtime with IO enabled.
    pub async fn serve(self, script: Arc<Script>) -> Result<(), ServerError> {
        let listener = TokioListener::from_std(self.listener).map_err(ServerError::Accept)?;
        let mut connections = JoinSet::new();
        loop {
            match poll_fn(|context| poll_accept(&listener, &mut connections, context)).await {
                Ok(stream) => {
                    connections.spawn(answer_all(stream, Arc::clone(&script)));
                }
                // The client left before it was served, which doesn't concern the others.
                Err(error) if matches!(error.kind(), ErrorKind::ConnectionAborted | ErrorKind::ConnectionReset) => {}
                Err(error) => return Err(ServerError::Accept(error)),
            }
        }
    }
}

/// Returns the next connection, and takes the ones that have ended out of `connections` on the way.
fn poll_accept(listener: &TokioListener, connections: &mut JoinSet<()>, context: &mut Context<'_>) -> Poll<io::Result<TcpStream>> {
    while let Poll::Ready(Some(_)) = connections.poll_join_next(context) {}
    listener.poll_accept(context).map_ok(|(stream, _)| stream)
}

/// Answers the requests on one connection until it ends.
async fn answer_all(stream: TcpStream, script: Arc<Script>) {
    let service = service_fn(|request: Request<Incoming>| {
        let script = Arc::clone(&script);
        async move {
            let (head, body) = request.into_parts();
            let body = body.collect().await?.to_bytes();
            Ok::<Response<Full<Bytes>>, hyper::Error>(script.respond(Request::from_parts(head, body)).map(Full::new))
        }
    });
    // How a connection ends doesn't concern the others, and when a request breaks off there's no one left to answer.
    let _ended = http1::Builder::new().serve_connection(TokioIo::new(stream), service).await;
}
