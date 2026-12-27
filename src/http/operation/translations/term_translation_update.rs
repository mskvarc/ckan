//! `term_translation_update`: writing the translation of a term.

use crate::model::{TermTranslation, TermTranslationDraft};

operation! {
    /// Writes the translation of a term into a language, replacing the one that's there.
    ///
    /// Calls the `term_translation_update` action, which only a sysadmin may use. No action deletes a translation.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::TermTranslationUpdate,
    ///     model::TermTranslationDraft,
    /// };
    ///
    /// let water = TermTranslationDraft::builder()
    ///     .term("water")
    ///     .lang_code("de")
    ///     .term_translation("Wasser")
    ///     .build();
    /// let update = TermTranslationUpdate::builder(&water).build();
    /// # let _ = update;
    /// ```
    TermTranslationUpdate<'a>, TermTranslationUpdateBuilder: "term_translation_update" -> TermTranslation;
    start {
        /// The translation.
        #[serde(flatten)]
        draft: &'a TermTranslationDraft,
    }
}
