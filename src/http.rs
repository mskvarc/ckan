//! The Action API over HTTP: requests, responses and errors.
//!
//! Everything here is pure: it builds requests and reads responses. Sending them is up to a
//! [`Client`](crate::client::Client), or to your own code if you bring your own HTTP library.
//!
//! ```
//! use ckan::http::{ApiEndpoint, operation::StatusShow};
//!
//! let endpoint = ApiEndpoint::builder()
//!     .base_url("https://data.example.org".parse()?)
//!     .build()?;
//! let request = endpoint.request(&StatusShow::builder().build())?;
//! assert_eq!(
//!     request.uri(),
//!     "https://data.example.org/api/3/action/status_show"
//! );
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! # The site
//!
//! [`ApiEndpoint`], [`ApiEndpointError`], [`SiteProfile`], [`Coverage`], [`Unsupported`].
//!
//! # Requests
//!
//! The operations live in [`operation`], and files that aren't the answer of an action in [`download`].
//!
//! [`RequestError`], [`Upload`], [`FileStream`], [`RequestBody`].
//!
//! # Responses
//!
//! [`decode`], [`Answered`], [`ChangedEntities`].
//!
//! # Errors of a site
//!
//! [`ResponseError`], [`BodyError`], [`ActionError`], [`ActionErrorKind`], [`ValidationErrors`], [`FieldError`],
//! [`ErrorPath`], [`ErrorSegment`].
//!
//! # Builders
//!
//! The builders for these types are in [`builders`].

pub use crate::http::{
    action_error::{ActionError, ActionErrorKind},
    answered::Answered,
    changed_entities::ChangedEntities,
    coverage::Coverage,
    endpoint::{ApiEndpoint, ApiEndpointError},
    file_stream::FileStream,
    request::RequestError,
    request_body::RequestBody,
    response::{BodyError, ResponseError, decode},
    site_profile::SiteProfile,
    unsupported::Unsupported,
    upload::Upload,
    validation_errors::{ErrorPath, ErrorSegment, FieldError, ValidationErrors},
};

mod action_error;
mod answered;
pub mod builders;
mod changed_entities;
mod coverage;
pub mod download;
mod endpoint;
mod file_stream;
mod form;
pub mod operation;
pub(crate) mod redirect;
mod request;
mod request_body;
pub(crate) mod response;
mod site_profile;
pub(crate) mod table_filter;
mod unsupported;
mod upload;
mod validation_errors;
