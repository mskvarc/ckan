//! Why a server isn't serving.

use crate::http::ApiEndpointError;
use std::{io, net::SocketAddr};
use url::ParseError;

/// Why a [`Server`](crate::scripted::Server) isn't serving, or has stopped.
///
/// The enum is `#[non_exhaustive]` because a server with more settings has more ways to fail.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ServerError {
    /// The server can't listen on the address.
    #[error("the server cannot listen on {address}")]
    Bind {
        /// The address.
        address: SocketAddr,
        /// Why.
        #[source]
        source: io::Error,
    },
    /// The address can't be part of a site's address, such as an IPv6 address with a zone.
    #[error("{address} cannot stand in the address of a site")]
    Address {
        /// The address.
        address: SocketAddr,
        /// Why.
        #[source]
        source: ParseError,
    },
    /// The site at the address is refused.
    #[error("the server cannot be the address of a site")]
    Endpoint(#[from] ApiEndpointError),
    /// The server can't take any more connections.
    #[error("the server can take no more connections")]
    Accept(#[source] io::Error),
}
