//! What a user signs in with.

use serde::Serialize;

secret_text! {
    /// A password.
    ///
    /// CKAN takes passwords of 8 characters or more. `Debug` shows a placeholder instead of the password, and there's
    /// no `Display`.
    ///
    /// ```
    /// use ckan::model::Password;
    ///
    /// let password = Password::from("correct horse battery");
    /// assert_eq!(format!("{password:?}"), "Password([redacted])");
    /// ```
    Password
}

secret_text! {
    /// What a site stores of a password: enough to check it, but nobody can read it.
    ///
    /// `Debug` shows a placeholder instead, and there's no `Display`, because anyone who has this can try passwords
    /// against it.
    ///
    /// ```
    /// use ckan::model::PasswordHash;
    ///
    /// let hash = PasswordHash::from("$pbkdf2-sha512$25000$c2FsdA$aGFzaA");
    /// assert_eq!(format!("{hash:?}"), "PasswordHash([redacted])");
    /// ```
    PasswordHash
}

/// A user's new password: the password itself, or what another site stores of it.
///
/// A plain text is taken as the password itself.
///
/// ```
/// use ckan::model::{NewPassword, PasswordHash};
///
/// let password = NewPassword::from("correct horse battery");
/// assert_eq!(format!("{password:?}"), "Plain(Password([redacted]))");
///
/// let moved = NewPassword::from(PasswordHash::from("$pbkdf2-sha512$25000$c2FsdA$aGFzaA"));
/// assert_eq!(format!("{moved:?}"), "Hash(PasswordHash([redacted]))");
/// ```
///
/// The enum is exhaustive: there's no other way to give CKAN a password.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub enum NewPassword {
    /// The password.
    #[serde(rename = "password")]
    Plain(Password),
    /// What `user_show` returns of a user's password, for moving the user to another site. CKAN takes it only from a
    /// sysadmin.
    #[serde(rename = "password_hash")]
    Hash(PasswordHash),
}

// There's no derive for this: a text is one of the variants.
impl From<&str> for NewPassword {
    fn from(password: &str) -> NewPassword {
        NewPassword::Plain(password.into())
    }
}

// There's no derive for this: a text is one of the variants.
impl From<String> for NewPassword {
    fn from(password: String) -> NewPassword {
        NewPassword::Plain(password.into())
    }
}

// No derive can convert each variant when two other conversions take a text.
impl From<Password> for NewPassword {
    fn from(password: Password) -> NewPassword {
        NewPassword::Plain(password)
    }
}

// No derive can convert each variant when two other conversions take a text.
impl From<PasswordHash> for NewPassword {
    fn from(hash: PasswordHash) -> NewPassword {
        NewPassword::Hash(hash)
    }
}
