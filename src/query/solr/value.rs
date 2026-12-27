//! Values in a query, and how text is escaped.

use jiff::civil::DateTime;
use std::fmt::{self, Display, Formatter, Write};

/// A value to compare a field with: a text, a number, a yes or no, or a time.
///
/// It's written in quotation marks, which is right for a field of any kind.
///
/// ```
/// use ckan::query::solr::Value;
/// use jiff::civil::date;
///
/// assert_eq!(
///     Value::from(r#"the "new" data"#).to_string(),
///     r#""the \"new\" data""#
/// );
/// assert_eq!(Value::from(-3).to_string(), r#""-3""#);
/// assert_eq!(
///     Value::from(date(2025, 1, 31).at(12, 0, 0, 0)).to_string(),
///     r#""2025-01-31T12\:00\:00Z""#
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Value(String);

/// Generates the conversion from each type whose own text is the value's text.
macro_rules! from_display {
    ($($plain:ty),*) => {
        $(
            // No derive can take the text of the value.
            impl From<$plain> for Value {
                fn from(value: $plain) -> Value {
                    Value(value.to_string())
                }
            }
        )*
    };
}

from_display!(&str, &String, String, bool, i32, i64, u32, u64, f64);

// No derive can add the `Z` that Solr wants. All times in CKAN are in UTC.
impl From<DateTime> for Value {
    fn from(time: DateTime) -> Value {
        Value(format!("{time}Z"))
    }
}

// The text is a phrase of the query language, which no derive can escape.
impl Display for Value {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_char('"')?;
        // A colon and a brace mean nothing in a phrase, but CKAN refuses a query with `_query_:` or `{!` anywhere in
        // it, unless they're escaped.
        escaped(&self.0, |character| matches!(character, '"' | '\\' | ':' | '{')).try_for_each(|character| formatter.write_char(character))?;
        formatter.write_char('"')
    }
}

/// The characters of `text`, with a backslash before each one that's `special`.
fn escaped(text: &str, special: fn(char) -> bool) -> impl Iterator<Item = char> {
    text.chars()
        .flat_map(move |character| special(character).then_some('\\').into_iter().chain([character]))
}

/// One word, or the start of one, escaped so that Solr takes every character of it literally.
///
/// The words in capitals that join and exclude clauses get a backslash too.
pub(super) fn literal(word: &str) -> String {
    let operator = matches!(word, "AND" | "OR" | "NOT").then_some('\\');
    operator
        .into_iter()
        .chain(escaped(word, |character| {
            character.is_whitespace()
                || matches!(
                    character,
                    '\\' | '+' | '-' | '&' | '|' | '!' | '(' | ')' | '{' | '}' | '[' | ']' | '^' | '"' | '~' | '*' | '?' | ':' | '/'
                )
        }))
        .collect()
}

/// The words of a text, each one a [`literal`], or `None` if it has none.
///
/// A word without a letter or a digit is left out. It doesn't find the text of any dataset, and a query with several
/// such words would find nothing at all.
pub(super) fn words(text: &str) -> Option<String> {
    let words: Vec<String> = text
        .split_whitespace()
        .filter(|word| word.contains(char::is_alphanumeric))
        .map(literal)
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
}
