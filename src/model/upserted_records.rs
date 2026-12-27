//! The answers of the calls that change a table's records.

use crate::model::{OtherFields, RawJson, Record, RecordId, UpsertMethod};
use serde::{Deserialize, Serialize};

/// Records that a call wrote to a table.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpsertedRecords {
    /// The resource the table belongs to.
    pub resource_id: RecordId,
    /// The method, if the call named one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<UpsertMethod>,
    /// The records.
    ///
    /// A site before 2.12 always returns them, the way you sent them. From 2.12 on you get them only if you ask, and
    /// then as they stand in the table afterwards, with their `_id`. JSON doesn't come back as JSON: you get an object
    /// with the JSON as text in its member `json`, or before 2.12 a list with that text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<Vec<Record>>,
    /// The call's other arguments, which CKAN repeats, and anything a plugin added.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// Records that a call deleted from a table.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeletedRecords {
    /// The resource the table belongs to.
    pub resource_id: RecordId,
    /// The call's filter, as it was sent.
    pub filters: Option<RawJson>,
    /// The records that were deleted, if you asked for them. There are never more than a search returns at once, which
    /// is 32000 unless the site is configured differently, and CKAN doesn't tell you when it deleted others too. A JSON
    /// value is an object with the JSON as text in its member `json`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_records: Option<Vec<Record>>,
    /// The call's other arguments, which CKAN repeats, and anything a plugin added.
    #[serde(flatten)]
    pub other: OtherFields,
}
