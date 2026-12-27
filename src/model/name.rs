//! The names of records, and CKAN's rules for them.

use crate::model::Unchecked;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// The most characters a name can have.
const LONGEST: usize = 100;
/// The fewest characters a name can have.
const SHORTEST: usize = 2;
/// The most bytes the name of a field can have. The database silently cuts off the rest, and then CKAN can't find the
/// field by its name.
const LONGEST_FIELD: usize = 63;
/// Names that the web interface uses in its own addresses.
const RESERVED: [&str; 3] = ["edit", "new", "search"];

/// Why a text isn't a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum NameError {
    /// The text is too short.
    #[error("it has fewer than {SHORTEST} characters")]
    TooShort,
    /// The text is too long.
    #[error("it has more than {LONGEST} characters")]
    TooLong,
    /// The text has a character that this kind of name can't have.
    #[error("it has the character {found:?}")]
    Character {
        /// The first such character.
        found: char,
    },
    /// The text is `edit`, `new` or `search`, which the web interface uses in its own addresses.
    #[error("it is reserved")]
    Reserved,
    /// The text is empty, and the name of a field can't be.
    #[error("it is empty")]
    Empty,
    /// The text is too long for the name of a field. A letter with an accent takes two bytes or more.
    #[error("it has more than {LONGEST_FIELD} bytes")]
    TooManyBytes,
    /// The text starts with `_`, which only the fields CKAN makes itself may do.
    #[error("it starts with `_`")]
    Underscore,
    /// The text starts or ends with a space.
    #[error("it starts or ends with a space")]
    OuterSpace,
}

/// Checks the length of a name and every character in it.
fn check(text: &str, allowed: fn(char) -> bool) -> Result<(), NameError> {
    let length = text.chars().count();
    if length < SHORTEST {
        return Err(NameError::TooShort);
    }
    if length > LONGEST {
        return Err(NameError::TooLong);
    }
    match text.chars().find(|&character| !allowed(character)) {
        Some(found) => Err(NameError::Character { found }),
        None => Ok(()),
    }
}

/// Checks a name that is part of an address, as CKAN's `name_validator` does.
fn check_address(text: &str) -> Result<(), NameError> {
    if RESERVED.contains(&text) {
        return Err(NameError::Reserved);
    }
    check(text, |character| matches!(character, 'a'..='z' | '0'..='9' | '_' | '-'))
}

/// Checks the name of a tag, as CKAN's `tag_length_validator` and `tag_name_validator` do.
fn check_tag(text: &str) -> Result<(), NameError> {
    check(text, |character| character.is_alphanumeric() || matches!(character, ' ' | '-' | '_' | '.'))
}

/// Checks the name of a vocabulary, as CKAN's `vocabulary_name_validator` does: it only looks at the length.
fn check_vocabulary(text: &str) -> Result<(), NameError> {
    check(text, |_| true)
}

/// Checks the name of a field, as `is_valid_field_name` does in CKAN 2.12, and against the database's limit. Older
/// releases also accept control characters.
fn check_field(text: &str) -> Result<(), NameError> {
    if text.is_empty() {
        return Err(NameError::Empty);
    }
    if text.len() > LONGEST_FIELD {
        return Err(NameError::TooManyBytes);
    }
    if text.starts_with('_') {
        return Err(NameError::Underscore);
    }
    if text.trim() != text {
        return Err(NameError::OuterSpace);
    }
    match text.chars().find(|character| *character == '"' || character.is_control()) {
        Some(found) => Err(NameError::Character { found }),
        None => Ok(()),
    }
}

/// Generates `pub struct $name`, a name that `$check` checks when you make one from text.
///
/// A name that comes from a site isn't checked: a plugin may have different rules, and one odd name must not make a
/// whole answer unreadable. Attributes written first, such as the doc comment, go on the struct.
macro_rules! checked_name {
    ($(#[$meta:meta])* $name:ident, $check:expr) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// The name as text.
            #[must_use]
            pub const fn as_str(&self) -> &str {
                self.0.as_str()
            }
        }

        // No derive can check the text.
        impl FromStr for $name {
            type Err = NameError;

            fn from_str(text: &str) -> Result<$name, NameError> {
                let check: fn(&str) -> Result<(), NameError> = $check;
                check(text)?;
                Ok($name(text.to_owned()))
            }
        }

        // There's no derive for this: the name was already checked, or it came from a site.
        impl From<$name> for Unchecked<$name> {
            fn from(name: $name) -> Unchecked<$name> {
                Unchecked::known(name)
            }
        }

        // There's no derive for this: the name is borrowed from a document, which keeps it.
        impl From<&$name> for Unchecked<$name> {
            fn from(name: &$name) -> Unchecked<$name> {
                Unchecked::known(name.clone())
            }
        }
    };
}

checked_name! {
    /// The name of a dataset, as it stands at the end of its address on the site.
    ///
    /// It's 2 to 100 characters long, made of lowercase letters without accents, digits, `-` and `_`, and it can't be
    /// `edit`, `new` or `search`.
    ///
    /// ```
    /// use ckan::model::DatasetName;
    ///
    /// assert!("air-quality-2025".parse::<DatasetName>().is_ok());
    /// assert!("Air quality".parse::<DatasetName>().is_err());
    /// ```
    ///
    /// A name that came from a site is kept as it is, because a plugin may have different rules.
    DatasetName, check_address
}

checked_name! {
    /// The name of a group, as it stands at the end of its address on the site. No organization can have the same one.
    ///
    /// The name of an [organization](OrganizationName) has its own type, because CKAN doesn't check which of the two a
    /// call is about: give an organization to a call for groups, and it changes or deletes that organization.
    ///
    /// It's 2 to 100 characters long, made of lowercase letters without accents, digits, `-` and `_`, and it can't be
    /// `edit`, `new` or `search`.
    ///
    /// ```
    /// use ckan::model::GroupName;
    ///
    /// assert!("water".parse::<GroupName>().is_ok());
    /// assert!("Water".parse::<GroupName>().is_err());
    /// ```
    ///
    /// A name that came from a site is kept as it is, because a plugin may have different rules.
    GroupName, check_address
}

checked_name! {
    /// The name of an organization, as it stands at the end of its address on the site. No group can have the same one.
    ///
    /// It's 2 to 100 characters long, made of lowercase letters without accents, digits, `-` and `_`, and it can't be
    /// `edit`, `new` or `search`.
    ///
    /// ```
    /// use ckan::model::OrganizationName;
    ///
    /// assert!("environment-agency".parse::<OrganizationName>().is_ok());
    /// assert!(
    ///     "Environment Agency"
    ///         .parse::<OrganizationName>()
    ///         .is_err()
    /// );
    /// ```
    ///
    /// A name that came from a site is kept as it is, because a plugin may have different rules.
    OrganizationName, check_address
}

checked_name! {
    /// The name of a user, which they sign in with.
    ///
    /// It's 2 to 100 characters long, made of lowercase letters without accents, digits, `-` and `_`, and it can't be
    /// `edit`, `new` or `search`.
    ///
    /// ```
    /// use ckan::model::UserName;
    ///
    /// assert!("ada".parse::<UserName>().is_ok());
    /// assert!("Ada".parse::<UserName>().is_err());
    /// ```
    ///
    /// A name that came from a site is kept as it is, because a plugin may have different rules.
    UserName, check_address
}

checked_name! {
    /// The name of a tag, which is also its text.
    ///
    /// It's 2 to 100 characters long, made of letters, digits, spaces, `-`, `_` and `.`.
    ///
    /// ```
    /// use ckan::model::TagName;
    ///
    /// assert!("water quality".parse::<TagName>().is_ok());
    /// assert!("water, air".parse::<TagName>().is_err());
    /// ```
    ///
    /// A name that came from a site is kept as it is, because a plugin may have different rules.
    TagName, check_tag
}

checked_name! {
    /// The name of a tag vocabulary.
    ///
    /// It's 2 to 100 characters long, and any character is allowed. It's best to stick to letters without accents,
    /// digits, `-` and `_`: with anything else, CKAN can't find the datasets that have a tag of the vocabulary, and
    /// `tag_show` answers without them or with an error.
    ///
    /// ```
    /// use ckan::model::VocabularyName;
    ///
    /// assert!("genres".parse::<VocabularyName>().is_ok());
    /// assert!("g".parse::<VocabularyName>().is_err());
    /// ```
    VocabularyName, check_vocabulary
}

checked_name! {
    /// The name of a field in a table.
    ///
    /// It's 1 to 63 bytes long, and nearly any character is allowed. It can't start with `_`, start or end with a
    /// space, or have a quotation mark or a control character in it.
    ///
    /// ```
    /// use ckan::model::FieldName;
    ///
    /// assert!("NO2 (µg/m³)".parse::<FieldName>().is_ok());
    /// assert!("_id".parse::<FieldName>().is_err());
    /// ```
    ///
    /// A name that came from a site is kept as it is, because CKAN makes some fields itself, such as `_id`.
    FieldName, check_field
}

#[cfg(test)]
mod tests {
    use crate::model::{FieldName, NameError};

    #[test]
    fn a_field_can_have_nearly_any_name() {
        let longest = "é".repeat(31);
        for name in ["$price", "a:b", "a%b", "a,b", "x desc", "it's", r"back\slash", "records", "é", &longest] {
            assert_eq!(name.parse::<FieldName>().map(|name| name.to_string()), Ok(name.to_owned()));
        }
        for (name, error) in [
            ("", NameError::Empty),
            (&*"é".repeat(32), NameError::TooManyBytes),
            ("_id", NameError::Underscore),
            ("a ", NameError::OuterSpace),
            (" ", NameError::OuterSpace),
            ("a\"b", NameError::Character { found: '"' }),
            ("a\tb", NameError::Character { found: '\t' }),
        ] {
            assert_eq!(name.parse::<FieldName>(), Err(error), "{name:?}");
        }
    }
}
