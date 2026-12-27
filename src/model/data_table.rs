//! A table that a call created or changed.

use crate::model::{FieldInfo, FieldName, FieldRef, FieldType, OtherFields, Record, RecordId, TableAlias, Trigger};
use serde::{Deserialize, Serialize};

/// A table that a call created or changed.
///
/// CKAN repeats what the call said and doesn't look at the table, so a field here is `None` if the call didn't set it.
/// To see the whole table, use `datastore_info`.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DataTable {
    /// The table's resource, which is how every other call names the table.
    pub resource_id: RecordId,
    /// The fields the call named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<TableField>>,
    /// The table's other names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aliases: Option<Vec<TableAlias>>,
    /// The fields that, taken together, are different in every record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_key: Option<Vec<FieldRef>>,
    /// The fields of each index.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indexes: Option<Vec<Vec<FieldRef>>>,
    /// The functions that are called for every record that's written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub triggers: Option<Vec<Trigger>>,
    /// The added records, each with the number CKAN gave it, if the call asked for them. A JSON value comes as an
    /// object that has the JSON as text in its member `json`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<Vec<Record>>,
    /// The call's other arguments, and anything a plugin added.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// A field that a call named.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TableField {
    /// The name.
    pub id: FieldName,
    /// The type the call gave the field, or the one CKAN guessed. For a field that was already there, it's `None` if
    /// the call didn't give a type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub field_type: Option<FieldType>,
    /// What the data dictionary says about the field, if the call set it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info: Option<FieldInfo>,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}
