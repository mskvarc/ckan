//! `api_token_list`: a user's API tokens.

use crate::model::{ApiToken, UserRef};

operation! {
    /// Lists a user's API tokens, without the tokens themselves.
    ///
    /// Calls the `api_token_list` action, which is open to that user and to sysadmins. From CKAN 2.12 on, the oldest
    /// token comes first.
    ///
    /// ```
    /// use ckan::http::operation::ApiTokenList;
    ///
    /// let list = ApiTokenList::builder("ada").build();
    /// # let _ = list;
    /// ```
    ApiTokenList, ApiTokenListBuilder: "api_token_list" -> Vec<ApiToken>;
    start {
        /// The user.
        user_id: UserRef,
    }
}
