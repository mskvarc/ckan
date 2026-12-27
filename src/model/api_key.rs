//! The key users had before there were tokens.

secret_text! {
    /// The key that users of an old site had before CKAN had API tokens.
    ///
    /// New users don't have one unless the site is set up to give it to them, and CKAN 2.10 and later don't accept one
    /// instead of a token. `Debug` shows a placeholder instead of the key, and there's no `Display`.
    ///
    /// ```
    /// use ckan::model::ApiKey;
    ///
    /// let key = ApiKey::from("6f0cf5a4-3cd0-4a5b-9a43-4b8f5f2ad3a0");
    /// assert_eq!(format!("{key:?}"), "ApiKey([redacted])");
    /// ```
    ApiKey
}
