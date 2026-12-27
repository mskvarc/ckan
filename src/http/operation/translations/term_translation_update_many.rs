//! `term_translation_update_many`: writing the translations of several terms.

use crate::model::{List, TermTranslationDraft};

operation! {
    /// Writes several translations, each replacing the one that's there.
    ///
    /// Calls the `term_translation_update_many` action, which only a sysadmin may use. If CKAN refuses one of the
    /// translations, it saves none of them, and it refuses an empty list. No action deletes a translation. CKAN answers
    /// with a sentence saying how many there were, which the crate doesn't read.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::TermTranslationUpdateMany,
    ///     model::TermTranslationDraft,
    /// };
    ///
    /// let german = [("water", "Wasser"), ("air", "Luft")].map(|(term, translation)| {
    ///     TermTranslationDraft::builder()
    ///         .term(term)
    ///         .lang_code("de")
    ///         .term_translation(translation)
    ///         .build()
    /// });
    /// let update = TermTranslationUpdateMany::builder(german).build();
    /// # let _ = update;
    /// ```
    TermTranslationUpdateMany, TermTranslationUpdateManyBuilder: "term_translation_update_many" -> ();
    start {
        /// The translations.
        data: List<TermTranslationDraft>,
    }
}
