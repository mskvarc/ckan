//! A typed client for the CKAN Action API.
//!
//! [CKAN](https://ckan.org) is the open source software behind many public data portals, and this crate lets you talk
//! to them from Rust. It covers the Action API of CKAN 2.10, 2.11 and 2.12 and of the plugins that ship with it:
//! datasets and resources, organizations and groups, users, the `DataStore`, activity streams and the rest.
//!
//! # Quick start
//!
//! ```no_run
//! # #[cfg(feature = "reqwest")]
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> anyhow::Result<()> {
//! use ckan::{
//!     client::{Client, ReqwestTransport},
//!     model::{DatasetChanges, DatasetDraft, ResourceDraft},
//!     query::solr::{field, text},
//! };
//!
//! let client = Client::builder()
//!     .base_url("https://data.example.org".parse()?)
//!     .token("eyJhbGciOiJIUzI1NiJ9.e30.x".parse()?)
//!     .transport(ReqwestTransport::try_default()?)
//!     .build()?
//!     .detect()
//!     .await?;
//! let datasets = client.datasets();
//!
//! // Search datasets.
//! let search = datasets
//!     .search()
//!     .q(text("air quality") & field("res_format").is("CSV"));
//! for dataset in search.rows(20).send().await?.results {
//!     println!("{}: {}", dataset.name, dataset.title.unwrap_or_default());
//! }
//!
//! // Publish a dataset with a resource.
//! let draft = DatasetDraft::builder()
//!     .name("air-quality-2025")
//!     .title("Air quality 2025")
//!     .owner_org("environment-agency")
//!     .build()?;
//! let readings = ResourceDraft::builder()
//!     .url("https://example.org/readings.csv")
//!     .build();
//! datasets.create(&draft).resources([readings]).send().await?;
//!
//! // Change one field.
//! let changes = DatasetChanges::builder().notes("Hourly means.").build()?;
//! datasets.patch("air-quality-2025", &changes).send().await?;
//! # Ok(())
//! # }
//! # #[cfg(not(feature = "reqwest"))]
//! # fn main() {}
//! ```
//!
//! # Several releases at once
//!
//! CKAN releases differ in the actions they have, in the arguments those take, and in what they do with an argument
//! they don't know: some refuse it, some ignore it, and with some calls you'd lose data. The crate has one client and
//! one set of types for all of them, and it won't send a call to a site that's known to misread it.
//!
//! What's known about a site, its release and its plugins, is kept in a `SiteProfile`. `Client::detect` asks the site
//! for both. If the site hides its release, a call that needs a later one is sent only when an older site would refuse
//! it with a clear error. You can also set the release by hand.
//!
//! # Actions of other plugins
//!
//! A portal can run dozens of plugins, each with actions of its own. To call one, implement the
//! `http::operation::Operation` trait for it, and `Client::send` sends it like any of the crate's own operations.
//!
//! # Testing
//!
//! With the `scripted` feature, a `scripted::Script` stands in for a site. Your test writes down the calls it expects
//! and the answer to each, and hands the script to the client as its transport.
//!
//! # Namespaces
//!
//! | Module | What's in it |
//! |---|---|
//! | `client` | The client, the handles that hold its calls, and the transports |
//! | `model` | The documents you exchange with a site, and the values in them |
//! | `query` | Solr queries, filters and sort orders for tables, and SQL |
//! | `http` | The operations and downloads, and the errors a site can answer with |
//! | `scripted` | A site that answers the way your test tells it to |
//!
//! Every item has exactly one path, and the crate root doesn't re-export anything.
//!
//! # Features
//!
//! With `default-features = false` you get the data model and the query languages, without an HTTP client or an async
//! runtime.
//!
//! | Feature | Default | Enables |
//! |---|---|---|
//! | `http` | yes | The Action API over HTTP and the client, without a transport |
//! | `reqwest` | yes | A transport built on `reqwest`, without TLS |
//! | `rustls` | yes | TLS through rustls |
//! | `reqwest-http2` | no | HTTP/2 |
//! | `reqwest-system-proxy` | no | The system's proxy settings |
//! | `native-tls` | no | TLS through the platform's own library |
//! | `scripted` | no | A scripted site, so you can test your code without a real one |
//! | `scripted-server` | no | The scripted site on a socket, with `hyper` and `tokio` |
//!
//! # In a browser
//!
//! The crate builds for `wasm32-unknown-unknown` with `default-features = false` and the `http` feature. You then give
//! the client a transport of your own, as `client::Transport` describes. The `reqwest` feature is a compile-time error
//! there, because in a browser `reqwest` runs on `fetch`, which follows redirects itself.

#![cfg_attr(docsrs, feature(doc_cfg))]

// On these targets `reqwest` is a different client that runs on the browser's `fetch`. It has no setting for redirects
// there, and `fetch` follows them itself, so we can't build the crate's transport on it.
#[cfg(all(feature = "reqwest", target_arch = "wasm32", any(target_os = "unknown", target_os = "none")))]
compile_error!(
    "the `reqwest` feature of `ckan` has no transport for a browser: set `default-features = false`, enable `http`, and give the client a transport of your own"
);

#[macro_use]
mod text_name;

#[cfg(feature = "http")]
pub mod client;
#[cfg(feature = "http")]
pub mod http;
pub mod model;
pub mod query;
#[cfg(feature = "scripted")]
pub mod scripted;
#[cfg(feature = "http")]
mod seal;
