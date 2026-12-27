//! The hash of an e-mail address.

text_name! {
    /// The MD5 hash of a lowercase e-mail address, which Gravatar uses to find a picture.
    ///
    /// ```
    /// use ckan::model::EmailHash;
    ///
    /// let hash = EmailHash::from("3ca676ea001e6066e190f860c7dc65c1");
    /// assert_eq!(hash.as_str().len(), 32);
    /// ```
    EmailHash
}
