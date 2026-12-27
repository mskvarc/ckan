//! Calls for working with API tokens.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        ApiTokenCreate,
        ApiTokenList,
        ApiTokenRevoke,
        builders::{ApiTokenCreateBuilder, ApiTokenListBuilder, ApiTokenRevokeBuilder},
    },
    model::{ApiTokenKey, UserRef},
};

/// Calls for working with API tokens, from [`Client::api_tokens`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, Transport};
///
/// async fn renew<T: Transport + Clone>(client: &Client<T>) -> Result<Client<T>> {
///     let tokens = client.api_tokens();
///     let old = tokens.list("ada").send().await?;
///     let new = tokens.create("ada", "nightly import").send().await?;
///     for token in old {
///         tokens.revoke(token.id).send().await?;
///     }
///     Ok(client.with_token(new.token))
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ApiTokens<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> ApiTokens<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> ApiTokens<'c, T, M> {
        ApiTokens { client }
    }

    /// Lists a user's API tokens, without the tokens themselves: `api_token_list`.
    pub fn list(&self, user: impl Into<UserRef>) -> ApiTokenListBuilder<&'c Client<T, M>> {
        ApiTokenList::by(self.client, user)
    }

    /// Creates an API token, which you'll only ever see in the answer: `api_token_create`.
    pub fn create(&self, user: impl Into<UserRef>, name: impl Into<String>) -> ApiTokenCreateBuilder<&'c Client<T, M>> {
        ApiTokenCreate::by(self.client, user, name)
    }

    /// Revokes an API token, by its id or by the token itself: `api_token_revoke`.
    pub fn revoke(&self, token: impl Into<ApiTokenKey>) -> ApiTokenRevokeBuilder<&'c Client<T, M>> {
        ApiTokenRevoke::by(self.client, token)
    }
}
