//! What a site returns about API tokens.

use crate::model::{OtherFields, RecordId, SecretToken};
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

/// What a site says about a user's API token. The token itself is shown only once, in a [`NewApiToken`].
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApiToken {
    /// The id, which is what `api_token_revoke` finds the token by. It gives away nothing about the token itself.
    pub id: RecordId,
    /// The name the user gave it. The database accepts a token without one.
    pub name: Option<String>,
    /// The user.
    pub user_id: RecordId,
    /// When it was created. The database accepts a token that doesn't say.
    pub created_at: Option<DateTime>,
    /// When it was last used, or `None` if it never was.
    pub last_access: Option<DateTime>,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// A new API token. CKAN won't show it again.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NewApiToken {
    /// The token. `Debug` doesn't show it.
    pub token: SecretToken,
    /// The token's id, from CKAN 2.12 on. `api_token_list` has it on every release.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<RecordId>,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// The token you mean, given by its id or as the token itself.
///
/// ```
/// use ckan::model::{ApiTokenKey, RecordId, SecretToken};
///
/// let listed = ApiTokenKey::from(RecordId::from("Ip3X_Sr1QWfDRHmndna4ee6Mcl"));
/// assert!(matches!(listed, ApiTokenKey::Id(_)));
///
/// let token: SecretToken = "eyJhbGciOiJIUzI1NiJ9.e30.x".parse()?;
/// assert!(matches!(ApiTokenKey::from(token), ApiTokenKey::Token(_)));
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The enum is exhaustive: CKAN has no other way to find a token.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub enum ApiTokenKey {
    /// The id, as `api_token_list` returns it.
    #[serde(rename = "jti")]
    Id(RecordId),
    /// The token itself.
    #[serde(rename = "token")]
    Token(SecretToken),
}

// No derive can convert each variant on its own.
impl From<RecordId> for ApiTokenKey {
    fn from(id: RecordId) -> ApiTokenKey {
        ApiTokenKey::Id(id)
    }
}

// There's no derive for this: the id is borrowed from a document, which keeps it.
impl From<&RecordId> for ApiTokenKey {
    fn from(id: &RecordId) -> ApiTokenKey {
        ApiTokenKey::Id(id.clone())
    }
}

// No derive can convert each variant on its own.
impl From<SecretToken> for ApiTokenKey {
    fn from(token: SecretToken) -> ApiTokenKey {
        ApiTokenKey::Token(token)
    }
}
