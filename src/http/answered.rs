//! The result of a call, and what came with it.

use crate::http::ChangedEntities;
use http::response::Parts;
use url::Url;

/// The result of a call, what CKAN sends along with it, and the head of the response.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can send more along with a result.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Answered<V> {
    /// The result.
    pub result: V,
    /// Where the site describes the action.
    pub help: Option<Url>,
    /// The records the call changed. Only some actions name them, and only from CKAN 2.12 on.
    pub changed_entities: Option<ChangedEntities>,
    /// The head of the response: its status, version and headers, and anything the transport attached to it.
    pub head: Parts,
}
