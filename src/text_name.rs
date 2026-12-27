//! Names that CKAN or a site's plugin chooses, and that a site sends as text.

/// Generates `pub struct $name`, a name that CKAN keeps as text. The crate doesn't check it, because a plugin can add
/// any name.
///
/// The type is read and written as a JSON string, converts from text, and has a `const` constructor for names you know
/// at compile time. Text also converts into a [`Change`](crate::model::Change) of the name, for the setters of a patch.
/// Attributes you write first, such as the doc comment, go on the struct.
macro_rules! text_name {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(
            Debug,
            Clone,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Hash,
            derive_more::Display,
            serde::Serialize,
            serde::Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(std::borrow::Cow<'static, str>);

        impl $name {
            /// The name `name`, for use in a constant.
            #[must_use]
            pub const fn from_static(name: &'static str) -> $name {
                $name(std::borrow::Cow::Borrowed(name))
            }

            /// The name as text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        // There's no derive for this: the conversion copies the text into the name.
        impl From<&str> for $name {
            fn from(name: &str) -> $name {
                $name(std::borrow::Cow::Owned(name.to_owned()))
            }
        }

        // There's no derive for this: the conversion copies the text into the name.
        impl From<&String> for $name {
            fn from(name: &String) -> $name {
                $name::from(name.as_str())
            }
        }

        // There's no derive for this: the conversion moves the text into the name.
        impl From<String> for $name {
            fn from(name: String) -> $name {
                $name(std::borrow::Cow::Owned(name))
            }
        }

        // There's no derive for this: the name is borrowed from another document, which keeps it.
        impl From<&$name> for $name {
            fn from(name: &$name) -> $name {
                name.clone()
            }
        }

        // There's no derive for this: the conversion turns the text into a name, and the name into a change.
        impl From<&str> for $crate::model::Change<$name> {
            fn from(name: &str) -> $crate::model::Change<$name> {
                $crate::model::Change::Set(name.into())
            }
        }

        // There's no derive for this: the conversion turns the text into a name, and the name into a change.
        impl From<&String> for $crate::model::Change<$name> {
            fn from(name: &String) -> $crate::model::Change<$name> {
                $crate::model::Change::Set(name.into())
            }
        }

        // There's no derive for this: the conversion turns the text into a name, and the name into a change.
        impl From<String> for $crate::model::Change<$name> {
            fn from(name: String) -> $crate::model::Change<$name> {
                $crate::model::Change::Set(name.into())
            }
        }
    };
}

/// Generates `pub struct $name`, the id or the name of a record. It's a [`text_name!`] that also converts from any
/// record's id and from the names listed after it.
///
/// CKAN takes either one wherever it looks up a record, so the text isn't checked.
macro_rules! record_ref {
    ($(#[$meta:meta])* $name:ident $(, from $from:ty)*) => {
        text_name! {
            $(#[$meta])*
            $name
        }

        record_ref!(@from $name: $crate::model::RecordId $(, $from)*);
    };
    (@from $name:ident: $($from:ty),*) => {
        $(
            // There's no derive for this: the text moves from one name into the other.
            impl From<$from> for $name {
                fn from(name: $from) -> $name {
                    $name::from(name.as_str())
                }
            }

            // There's no derive for this: the text is copied, and the document it's borrowed from keeps its own.
            impl From<&$from> for $name {
                fn from(name: &$from) -> $name {
                    $name::from(name.as_str())
                }
            }
        )*
    };
}
