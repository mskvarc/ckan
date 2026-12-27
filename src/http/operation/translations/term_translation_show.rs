//! `term_translation_show`: the translations of some terms.

use crate::model::{List, Locale, TermTranslation};
use serde::Serializer;

operation! {
    /// Shows the translations of some terms.
    ///
    /// Calls the `term_translation_show` action, which is open to everyone. Terms without a translation aren't in the
    /// result. [`TermTranslationShowAll`](crate::http::operation::TermTranslationShowAll) returns the translations of
    /// every term.
    ///
    /// ```
    /// use ckan::http::operation::TermTranslationShow;
    ///
    /// let show = TermTranslationShow::builder(["water", "air"]).lang_codes(["de", "fr"]).build();
    /// # let _ = show;
    /// ```
    TermTranslationShow, TermTranslationShowBuilder: "term_translation_show" -> Vec<TermTranslation>;
    start {
        /// The terms, written the way they were when they were translated. An empty list finds nothing.
        #[serde(serialize_with = "at_least_one")]
        terms: List<String>,
    }
    optional {
        /// Only translations into these languages. An empty list finds nothing.
        #[builder(into)]
        lang_codes: List<Locale>,
    }
}

/// Writes the terms, or a single empty term if there are none. CKAN takes an empty list to mean every term, but it has
/// no empty term, so it finds nothing for one.
fn at_least_one<S: Serializer>(terms: &List<String>, serializer: S) -> Result<S::Ok, S::Error> {
    match terms.as_slice() {
        [] => serializer.collect_seq([""]),
        terms => serializer.collect_seq(terms),
    }
}
