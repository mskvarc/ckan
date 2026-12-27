//! A media type as a site keeps it.

use mediatype::{MediaType, MediaTypeError};

text_name! {
    /// A media type as a resource has it.
    ///
    /// It's kept as text because CKAN accepts anything here, and portals do have values like `CSV` in this field.
    ///
    /// ```
    /// use ckan::model::MediaTypeText;
    /// use mediatype::{MediaType, names};
    ///
    /// let mimetype = MediaTypeText::from("text/csv; charset=utf-8");
    /// assert_eq!(
    ///     mimetype.media_type()?.essence(),
    ///     MediaType::new(names::TEXT, names::CSV)
    /// );
    /// assert!(MediaTypeText::from("CSV").media_type().is_err());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    MediaTypeText
}

impl MediaTypeText {
    /// Reads the text as a media type.
    ///
    /// # Errors
    ///
    /// Returns [`MediaTypeError`] when the text isn't a media type.
    pub fn media_type(&self) -> Result<MediaType<'_>, MediaTypeError> {
        MediaType::parse(self.as_str())
    }
}
