//! Searching a table for words.

use crate::model::FieldRef;
use indexmap::IndexMap;
use serde::Serialize;

text_name! {
    /// The language of the words a search looks for, as the database names it, such as `english` or `simple`.
    ///
    /// ```
    /// use ckan::model::TextLanguage;
    ///
    /// let language = TextLanguage::from("german");
    /// assert_eq!(language.as_str(), "german");
    /// ```
    TextLanguage
}

/// Words to look for in a table: in all fields, or separate ones for each field.
///
/// A plain text is looked for in all fields.
///
/// ```
/// use ckan::model::TextSearch;
///
/// let everywhere = TextSearch::from("coastal station");
/// let in_fields = TextSearch::in_fields([("station", "east"), ("notes", "coast")]);
/// assert_eq!(
///     serde_json::to_string(&[everywhere, in_fields])?,
///     r#"["coastal station",{"station":"east","notes":"coast"}]"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// CKAN reads a text that is a JSON object as fields, so text that a person typed is safer in `full_text`, which CKAN
/// takes as it is. Without any words, a search finds every record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct TextSearch(Words);

/// The words, and where to look for them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
enum Words {
    /// In all fields.
    Everywhere(String),
    /// Separate words for each field.
    InFields(IndexMap<FieldRef, String>),
}

impl TextSearch {
    /// Takes the words that each field has to have. If a field is there twice, its last words count.
    #[must_use]
    pub fn in_fields<F: Into<FieldRef>, W: Into<String>>(words: impl IntoIterator<Item = (F, W)>) -> TextSearch {
        let words = words.into_iter().map(|(field, words)| (field.into(), words.into()));
        TextSearch(Words::InFields(words.collect()))
    }
}

// No derive can convert just one variant.
impl From<&str> for TextSearch {
    fn from(words: &str) -> TextSearch {
        TextSearch::from(words.to_owned())
    }
}

// No derive can convert just one variant.
impl From<&String> for TextSearch {
    fn from(words: &String) -> TextSearch {
        TextSearch::from(words.as_str())
    }
}

// No derive can convert just one variant.
impl From<String> for TextSearch {
    fn from(words: String) -> TextSearch {
        TextSearch(Words::Everywhere(words))
    }
}
