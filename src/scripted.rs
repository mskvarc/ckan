//! A scripted site: answers written down in advance, so you can test your code without a CKAN site.
//!
//! A [`Script`] is a list of [`Expectation`]s, each a call and the [`Answer`]s it gets. The call can be one of the
//! crate's operations, one of your own, or a download. The script is a [`Transport`](crate::client::Transport), so a
//! [`Client`](crate::client::Client) sends through it and you don't need a socket:
//!
//! ```
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> anyhow::Result<()> {
//! use ckan::{
//!     client::Client,
//!     http::{
//!         ActionErrorKind,
//!         ApiEndpoint,
//!         operation::{PackageDelete, PackageList},
//!     },
//!     model::RawJson,
//!     scripted::{Answer, Expectation, Script},
//! };
//!
//! let address = "https://data.example.org";
//! let list = PackageList::builder().build();
//! let delete = PackageDelete::builder("air-quality-2025").build();
//! let names = RawJson::try_new(&["air-quality-2025", "rivers"])?;
//! let script = Script::builder()
//!     .endpoint(ApiEndpoint::builder().base_url(address.parse()?).build()?)
//!     .expectation(Expectation::of(&list).answer(Answer::result(names)))
//!     .expectation(Expectation::of(&delete).answer(Answer::error(
//!         ActionErrorKind::Authorization,
//!         "Access denied",
//!     )))
//!     .build()?;
//!
//! let client = Client::builder()
//!     .base_url(address.parse()?)
//!     .transport(&script)
//!     .build()?;
//! let datasets = client.datasets();
//! assert_eq!(datasets.list().send().await?.len(), 2);
//! let refused = datasets
//!     .delete("air-quality-2025")
//!     .send()
//!     .await
//!     .unwrap_err();
//! assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
//! script.verify()?;
//! # Ok(())
//! # }
//! ```
//!
//! You write a result as the JSON a site sends, and the operation reads it when the script is built. That way a script
//! can't answer with something the client then fails to read, unless that's what your test wants: [`Answer::response`]
//! takes any response at all.
//!
//! [`Script::verify`] fails when an expectation wasn't called as often as it asks, or when a request matched no
//! expectation. [`Script::received`] has every request as it was sent.
//!
//! With the `scripted-server` feature, a `Server` answers from a script on a socket, for a client in another process or
//! one that uses another HTTP library.
//!
//! # Scripts
//!
//! [`Script`], [`Expectation`], [`Calls`], [`Strictness`].
//!
//! # Answers
//!
//! [`Answer`].
//!
//! # Errors
//!
//! [`ScriptError`], [`Unmet`], [`UnmetExpectation`], [`UnmatchedRequest`].
#![cfg_attr(feature = "scripted-server", doc = "")]
#![cfg_attr(feature = "scripted-server", doc = "# Server")]
#![cfg_attr(feature = "scripted-server", doc = "")]
#![cfg_attr(feature = "scripted-server", doc = "[`Server`], [`ServerError`].")]
//!
//! # Builders
//!
//! The builders for these types are in [`builders`].

pub use crate::scripted::{
    answer::Answer,
    calls::Calls,
    expectation::Expectation,
    script::Script,
    script_error::ScriptError,
    strictness::Strictness,
    unmet::{UnmatchedRequest, Unmet, UnmetExpectation},
};
#[cfg(feature = "scripted-server")]
pub use crate::scripted::{server::Server, server_error::ServerError};

mod answer;
pub mod builders;
mod call;
mod calls;
mod expectation;
mod form;
mod rule;
mod script;
mod script_error;
#[cfg(feature = "scripted-server")]
mod server;
#[cfg(feature = "scripted-server")]
mod server_error;
mod strictness;
mod transport;
mod unmet;
