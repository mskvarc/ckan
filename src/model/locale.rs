//! The language of a site or of a translation.

text_name! {
    /// A language as CKAN names it, such as `en` or `pt_BR`.
    ///
    /// This isn't a BCP 47 language tag: CKAN puts an underscore before the region and has names of its own, such as
    /// `en@piratelang`.
    ///
    /// ```
    /// use ckan::model::Locale;
    ///
    /// let locale = Locale::from("pt_BR");
    /// assert_eq!(locale.to_string(), "pt_BR");
    /// ```
    Locale
}
