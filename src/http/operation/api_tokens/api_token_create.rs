//! `api_token_create`: a new API token.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::{NewApiToken, OtherFields, TokenLifetime, UserRef},
};

operation! {
    /// Creates an API token for a user.
    ///
    /// Calls the `api_token_create` action, which is open to that user and to sysadmins. CKAN shows the token only in
    /// the answer to this call.
    ///
    /// ```
    /// use ckan::http::operation::ApiTokenCreate;
    ///
    /// let create = ApiTokenCreate::builder("ada", "nightly import").build();
    /// # let _ = create;
    /// ```
    ApiTokenCreate, ApiTokenCreateBuilder: "api_token_create" -> NewApiToken;
    start {
        /// The user.
        user: UserRef,
        /// A name the user will recognise the token by.
        name: String,
    }
    optional {
        /// How long the token works. Needs the `expire_api_token` plugin: a site without it silently ignores the
        /// argument, and the token never expires. A site with the plugin refuses a call that doesn't set it.
        #[builder(into)]
        #[serde(flatten)]
        expires_in: TokenLifetime,
        /// Arguments that a plugin of the site adds.
        #[serde(flatten)]
        other: OtherFields,
    }
    requirement |create| Requirement::any().and(create.expires_in.is_some().then(|| {
        Requirement::plugin("expire_api_token", SiteReaction::Misreads).of_argument("expires_in")
    }));
}
