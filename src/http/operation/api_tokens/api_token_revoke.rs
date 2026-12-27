//! `api_token_revoke`: revoking an API token.

use crate::model::ApiTokenKey;

operation! {
    /// Revokes an API token, by its id or by the token itself.
    ///
    /// Calls the `api_token_revoke` action, which is open to the user the token belongs to and to sysadmins. If there's
    /// no such token, a sysadmin gets a success and anyone else gets an `Authorization` error.
    ///
    /// ```
    /// use ckan::{http::operation::ApiTokenRevoke, model::RecordId};
    ///
    /// let id = RecordId::from("Ip3X_Sr1QWfDRHmndna4ee6Mcl");
    /// let revoke = ApiTokenRevoke::builder(id).build();
    /// # let _ = revoke;
    /// ```
    ApiTokenRevoke, ApiTokenRevokeBuilder: "api_token_revoke" -> ();
    start {
        /// The token.
        #[serde(flatten)]
        token: ApiTokenKey,
    }
}
