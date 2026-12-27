//! How long an API token works.

use serde::Serialize;
use std::time::Duration;

/// How long an API token works, on a site with the `expire_api_token` plugin.
///
/// You make one from a [`Duration`]. Only its whole seconds count, and CKAN refuses anything shorter than a second.
///
/// ```
/// use ckan::model::TokenLifetime;
/// use std::time::Duration;
///
/// let week = TokenLifetime::from(Duration::from_secs(7 * 24 * 60 * 60));
/// assert_eq!(
///     serde_json::to_string(&week)?,
///     r#"{"expires_in":604800,"unit":1}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct TokenLifetime {
    /// How many units it lasts.
    expires_in: u64,
    /// How many seconds a unit has.
    unit: u32,
}

// No derive can count the seconds.
impl From<Duration> for TokenLifetime {
    fn from(lifetime: Duration) -> TokenLifetime {
        TokenLifetime {
            expires_in: lifetime.as_secs(),
            unit: 1,
        }
    }
}
