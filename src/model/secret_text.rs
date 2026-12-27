//! Texts that must not be shown.

/// Generates `pub struct $name`, a text that `Debug` doesn't show and that has no `Display`.
///
/// `Serialize` writes the text itself, because that's how a password is sent, and how you store what a site returned.
/// Attributes written first, such as the doc comment, go on the struct.
macro_rules! secret_text {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, Hash, derive_more::Debug, serde::Serialize, serde::Deserialize)]
        #[debug("{}([redacted])", stringify!($name))]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// Returns the text without its protection, so you can store it or hand it to other code.
            #[must_use]
            pub const fn expose(&self) -> &str {
                self.0.as_str()
            }
        }

        // There's no derive for this: the conversion copies the text.
        impl From<&str> for $name {
            fn from(text: &str) -> $name {
                $name(text.to_owned())
            }
        }

        // There's no derive for this: the conversion moves the text.
        impl From<String> for $name {
            fn from(text: String) -> $name {
                $name(text)
            }
        }
    };
}
