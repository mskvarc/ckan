//! What an SQL query on the `DataStore` finds.

use crate::model::{Field, OtherFields, Record};
use serde::{Deserialize, Serialize};

/// The records an SQL query found.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SqlRecords {
    /// The fields of the records, in order.
    pub fields: Vec<Field>,
    /// The records. CKAN 2.10 writes a value of type `numeric` as text, and later releases write it as a number.
    pub records: Vec<Record>,
    /// Whether the query found more than the site returns at once, which is 32000 records unless the site is configured
    /// differently.
    #[serde(default)]
    pub records_truncated: bool,
    /// The query, which CKAN repeats, and anything a plugin added.
    #[serde(flatten)]
    pub other: OtherFields,
}
