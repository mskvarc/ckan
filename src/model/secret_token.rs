//! The token you authenticate with.

use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// An API token, which authenticates you to a site.
///
/// CKAN shows it once, when it's created. `Debug` shows a placeholder instead, and there's no `Display`. `Serialize`
/// writes the token itself, so if you store the answer of `api_token_create`, you have it.
///
/// The token is sent as it is. CKAN silently ignores one with `Bearer` in front and treats you as anonymous, so a text
/// with a space is refused here.
///
/// ```
/// use ckan::model::SecretToken;
///
/// let token: SecretToken = "eyJhbGciOiJIUzI1NiJ9.e30.x".parse()?;
/// assert_eq!(format!("{token:?}"), "SecretToken([redacted])");
/// assert!(
///     "Bearer eyJhbGciOiJIUzI1NiJ9.e30.x"
///         .parse::<SecretToken>()
///         .is_err()
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash, derive_more::Debug, Serialize, Deserialize)]
#[debug("SecretToken([redacted])")]
#[serde(try_from = "String")]
pub struct SecretToken(String);

/// Why a text isn't a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum SecretTokenError {
    /// The text is empty.
    #[error("a token cannot be empty")]
    Empty,
    /// The text has a space or a line break in it, such as the one after `Bearer` or at the end of a file.
    #[error("a token has no spaces or line breaks, and no `Bearer` before it")]
    Whitespace,
    /// The text has a character that no header can carry.
    #[error("a token has only visible ASCII characters")]
    NotVisibleAscii,
}

impl SecretToken {
    /// Returns the token without its protection, so you can store it or hand it to other code.
    ///
    /// ```
    /// use ckan::model::SecretToken;
    ///
    /// let token: SecretToken = "eyJhbGciOiJIUzI1NiJ9.e30.x".parse()?;
    /// assert_eq!(token.expose(), "eyJhbGciOiJIUzI1NiJ9.e30.x");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// Checks that a header can carry the text and that CKAN reads it as a token.
fn check(text: &str) -> Result<(), SecretTokenError> {
    if text.is_empty() {
        return Err(SecretTokenError::Empty);
    }
    if text.contains(char::is_whitespace) {
        return Err(SecretTokenError::Whitespace);
    }
    if !text.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(SecretTokenError::NotVisibleAscii);
    }
    Ok(())
}

// No derive can check the text.
impl TryFrom<String> for SecretToken {
    type Error = SecretTokenError;

    fn try_from(text: String) -> Result<SecretToken, SecretTokenError> {
        check(&text)?;
        Ok(SecretToken(text))
    }
}

// No derive can check the text.
impl FromStr for SecretToken {
    type Err = SecretTokenError;

    fn from_str(text: &str) -> Result<SecretToken, SecretTokenError> {
        SecretToken::try_from(text.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{SecretToken, SecretTokenError};

    fn refused(text: &str) -> Option<SecretTokenError> {
        text.parse::<SecretToken>().err()
    }

    #[test]
    fn a_text_ckan_would_not_read_as_a_token_is_refused() {
        assert_eq!(refused(""), Some(SecretTokenError::Empty));
        assert_eq!(refused("Bearer abc"), Some(SecretTokenError::Whitespace));
        assert_eq!(refused("abc\n"), Some(SecretTokenError::Whitespace));
        assert_eq!(refused("abc\u{7f}"), Some(SecretTokenError::NotVisibleAscii));
        assert_eq!(refused("čšž"), Some(SecretTokenError::NotVisibleAscii));
        assert_eq!(refused("0a1b-2c3d"), None);
    }

    #[test]
    fn neither_the_token_nor_the_reason_it_is_refused_shows_its_text() {
        let token: SecretToken = "hunter2".parse().unwrap();
        assert!(!format!("{token:?} {token:#?}").contains("hunter2"));
        let error = refused("Bearer hunter2").unwrap();
        assert!(!format!("{error} {error:?}").contains("hunter2"));
    }
}
