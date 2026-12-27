//! Records as text.

use serde::{Deserialize, Serialize};

/// Generates `pub struct $name`, which holds the records of a page as one text.
///
/// Attributes written first, such as the doc comment, end up on the struct.
macro_rules! delimited_records {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// The text.
            #[must_use]
            pub const fn as_str(&self) -> &str {
                self.0.as_str()
            }

            /// Takes the text out.
            #[must_use]
            pub fn into_string(self) -> String {
                self.0
            }

            /// Returns whether there are no records.
            #[must_use]
            pub const fn is_empty(&self) -> bool {
                self.0.is_empty()
            }
        }
    };
}

delimited_records! {
    /// The records of a page as comma-separated values, one record per line and no header.
    ///
    /// An empty field is written as empty text. Lists and JSON are written as JSON, so an empty one is `null`.
    ///
    /// ```
    /// use ckan::model::CsvRecords;
    ///
    /// let records: CsvRecords = serde_json::from_str(r#""1,East,21.5\n2,West,\n""#)?;
    /// assert_eq!(records.as_str().lines().count(), 2);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    CsvRecords
}

delimited_records! {
    /// The records of a page as tab-separated values, one record per line and no header.
    ///
    /// An empty field is written as empty text. Lists and JSON are written as JSON, so an empty one is `null`.
    ///
    /// ```
    /// use ckan::model::TsvRecords;
    ///
    /// let records: TsvRecords = serde_json::from_str(r#""1\tEast\t21.5\n""#)?;
    /// assert_eq!(records.as_str().trim_end().split('\t').nth(1), Some("East"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    TsvRecords
}
