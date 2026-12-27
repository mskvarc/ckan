//! `term_translation_show`: every translation.

use crate::model::{List, Locale, TermTranslation};

operation! {
    /// Shows the translations of every term on the site. CKAN has no limit here.
    ///
    /// Calls the `term_translation_show` action, which is open to everyone, with an empty list of terms.
    ///
    /// ```
    /// use ckan::http::operation::TermTranslationShowAll;
    ///
    /// let show = TermTranslationShowAll::builder().lang_codes(["de"]).build();
    /// # let _ = show;
    /// ```
    TermTranslationShowAll, TermTranslationShowAllBuilder: "term_translation_show" -> Vec<TermTranslation>;
    constant {
        /// Asks for all of them.
        terms: [&'static str; 0] = [],
    }
    optional {
        /// Only translations into these languages. An empty list finds nothing.
        #[builder(into)]
        lang_codes: List<Locale>,
    }
}
