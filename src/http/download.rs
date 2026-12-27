//! Files on a site that aren't the answer to an action.
//!
//! [`ApiEndpoint::download_request`](crate::http::ApiEndpoint::download_request) turns a download into an HTTP request,
//! and a [`Client`](crate::client::Client) sends it.
//!
//! # Downloads
//!
//! [`DatastoreDump`], [`DumpFormat`], [`ResourceDownload`], [`FileDownload`].
//!
//! # Writing a download
//!
//! [`Download`].
//!
//! # Builders
//!
//! The builders for these types are in [`builders`].

pub use crate::http::download::{
    binding::Download,
    datastore_dump::{DatastoreDump, DumpFormat},
    file_download::FileDownload,
    resource_download::ResourceDownload,
};

mod binding;
pub mod builders;
mod datastore_dump;
mod file_download;
mod resource_download;
