//! A client for a CKAN site.
//!
//! A client has two parts: an [`ApiEndpoint`](crate::http::ApiEndpoint), which says where the site is and what's known
//! about it, and a [`Transport`]. Its handles group the calls, and each call is a builder that ends with `send()`.
//!
//! # Clients and transports
//!
//! [`Client`], [`Transport`], [`StreamingTransport`],
#![cfg_attr(
    all(feature = "reqwest", not(all(target_arch = "wasm32", any(target_os = "unknown", target_os = "none")))),
    doc = "[`ReqwestTransport`], [`ReqwestBody`], [`ReqwestError`], [`ReqwestBuildError`],"
)]
//! [`ClientError`], [`Answering`], [`ResultOnly`], [`WithHead`].
//!
//! # Handles
//!
//! [`Datasets`], [`Relationships`], [`Resources`], [`ResourceViews`], [`Groups`], [`Organizations`], [`Members`],
//! [`Users`], [`Collaborators`], [`ApiTokens`], [`Follows`], [`Tags`], [`Vocabularies`], [`Translations`], [`Files`],
//! [`Datastore`], [`Datapusher`], [`Activities`], [`Jobs`], [`TaskStatuses`], [`Site`].
//!
//! # Lists and files
//!
//! [`Pages`], [`Downloading`], [`Downloaded`], [`DownloadStream`].
//!
//! # Builders
//!
//! The builders for these types are in [`builders`].

// Left out in a browser, where the crate root already refuses the feature with a single error.
#[cfg(all(feature = "reqwest", not(all(target_arch = "wasm32", any(target_os = "unknown", target_os = "none")))))]
pub use crate::client::reqwest::{ReqwestBody, ReqwestBuildError, ReqwestError, ReqwestTransport};
pub use crate::client::{
    activities::Activities,
    answering::{Answering, ResultOnly, WithHead},
    api_client::Client,
    api_tokens::ApiTokens,
    collaborators::Collaborators,
    datapusher::Datapusher,
    datasets::Datasets,
    datastore::Datastore,
    downloading::{DownloadStream, Downloaded, Downloading},
    error::ClientError,
    files::Files,
    follows::Follows,
    groups::Groups,
    jobs::Jobs,
    members::Members,
    organizations::Organizations,
    pages::Pages,
    relationships::Relationships,
    resource_views::ResourceViews,
    resources::Resources,
    site::Site,
    streaming_transport::StreamingTransport,
    tags::Tags,
    task_statuses::TaskStatuses,
    translations::Translations,
    transport::Transport,
    users::Users,
    vocabularies::Vocabularies,
};

mod activities;
mod answering;
mod api_client;
mod api_tokens;
pub mod builders;
mod collaborators;
mod datapusher;
mod datasets;
mod datastore;
mod downloading;
mod error;
mod files;
mod follows;
mod groups;
mod handles;
mod jobs;
mod members;
mod organizations;
mod pages;
mod relationships;
#[cfg(all(feature = "reqwest", not(all(target_arch = "wasm32", any(target_os = "unknown", target_os = "none")))))]
mod reqwest;
mod resource_views;
mod resources;
mod site;
mod streaming_transport;
mod tags;
mod task_statuses;
mod translations;
mod transport;
mod users;
mod vocabularies;
