//! Translations of terms.

use crate::model::Locale;
use serde::{Deserialize, Serialize};

/// A term in another language, as a site returns it.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TermTranslation {
    /// The term, in the site's language.
    pub term: String,
    /// The term in the other language.
    pub term_translation: String,
    /// The other language.
    pub lang_code: Locale,
}

/// A term in another language, as you send it.
///
/// A site has one translation of a term for each language, and a second one replaces it. CKAN refuses an empty text in
/// any of the three fields, and doesn't check the language.
///
/// ```
/// use ckan::model::TermTranslationDraft;
///
/// let water = TermTranslationDraft::builder()
///     .term("water")
///     .lang_code("de")
///     .term_translation("Wasser")
///     .build();
/// assert_eq!(
///     serde_json::to_string(&water)?,
///     r#"{"term":"water","lang_code":"de","term_translation":"Wasser"}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, bon::Builder)]
#[non_exhaustive]
pub struct TermTranslationDraft {
    /// The term, in the site's language, such as a tag or the title of a group.
    #[builder(into)]
    term: String,
    /// The other language.
    #[builder(into)]
    lang_code: Locale,
    /// The term in the other language.
    #[builder(into)]
    term_translation: String,
}
