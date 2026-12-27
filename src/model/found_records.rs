//! What a search of a table finds.

use crate::model::{Field, NextPage, OtherFields};
use serde::{Deserialize, Serialize};

/// The records a table search found, in the format `R` that the operation asks for.
///
/// Each format has its own type: a list of [`Record`](crate::model::Record)s, a list of lists of values, or a text as
/// [`CsvRecords`](crate::model::CsvRecords) or [`TsvRecords`](crate::model::TsvRecords).
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FoundRecords<R> {
    /// The fields of the records, in order. It's empty if the search named the fields with an empty list.
    #[serde(default)]
    pub fields: Vec<Field>,
    /// The records on this page.
    pub records: R,
    /// How many records the search found across all pages, or `None` if it was told not to count them.
    ///
    /// CKAN 2.12 stores how many records a table has, and returns that number for a search that has no filter, no text
    /// and no `distinct`. [`RecordCount`](crate::model::RecordCount) says when the number is wrong.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    /// Whether `total` is an estimate. CKAN 2.12 doesn't say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_was_estimated: Option<bool>,
    /// The most records a page has. It's less than you asked for if the site has a lower limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// Where the next page starts, if the search asked for it, is sorted by `_id` and found something. The last page
    /// has one too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<NextPage>,
    /// The arguments of the search, which CKAN repeats, and anything a plugin added.
    #[serde(flatten)]
    pub other: OtherFields,
}
