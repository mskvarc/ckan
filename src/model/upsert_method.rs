//! How records are written to a table.

use serde::{Deserialize, Serialize};

/// What happens to a record whose key is already in the table, and to one whose key isn't.
///
/// The key is the table's primary key, or `_id` if a record has it.
///
/// The enum is exhaustive: CKAN has no other method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpsertMethod {
    /// If the key is already there, the record changes the fields it has. Any other record is added. The table needs a
    /// primary key, or each record needs an `_id`.
    #[default]
    Upsert,
    /// Every record is added, and CKAN refuses all of them if one of the keys is already there. This is the fastest
    /// method, and the only one for a table without a primary key.
    Insert,
    /// Every record changes the fields it has, and CKAN refuses all of them if one of the keys isn't there.
    Update,
}
