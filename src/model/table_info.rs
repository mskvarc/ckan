//! What a site knows about a table.

use crate::model::{Field, OtherFields, RecordId, TableAlias};
use serde::{Deserialize, Serialize};

/// What a site knows about a table: its size and its fields.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TableInfo {
    /// The table as a whole, or `None` if the call left it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<TableMeta>,
    /// The fields, without the ones CKAN makes itself.
    #[serde(default)]
    pub fields: Vec<Field>,
}

/// A table as a whole.
///
/// When the database fails to answer a question, CKAN 2.10 and 2.11 silently leave out everything that comes after it.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TableMeta {
    /// The table's resource, even if the call used an alias.
    pub id: RecordId,
    /// How many records the table has, counted for each call.
    pub count: Option<u64>,
    /// The size of the records in bytes.
    pub size: Option<u64>,
    /// The size of the indexes in bytes.
    pub idx_size: Option<u64>,
    /// The size of the whole `DataStore` database in bytes.
    pub db_size: Option<u64>,
    /// What the table is in the database.
    pub table_type: Option<TableType>,
    /// The table's other names.
    #[serde(default)]
    pub aliases: Vec<TableAlias>,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// What a table is in the database.
///
/// The enum is `#[non_exhaustive]` because the database can have more kinds, which end up in [`Other`](Self::Other).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TableType {
    /// A table, which is what `datastore_create` makes.
    #[serde(rename = "BASE TABLE")]
    Table,
    /// A view.
    #[serde(rename = "VIEW")]
    View,
    /// A view whose records are stored.
    #[serde(rename = "MATERIALIZED VIEW")]
    MaterializedView,
    /// A table in another database.
    #[serde(rename = "FOREIGN TABLE")]
    ForeignTable,
    /// Anything else, as the database names it.
    #[serde(untagged)]
    Other(String),
}
