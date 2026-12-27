//! The indexes of a table.

use crate::model::{FieldRef, List};
use serde::Serialize;

/// An index of a table: one field, or several together.
///
/// ```
/// use ckan::model::TableIndex;
///
/// let index = TableIndex::from(["station", "measured"]);
/// assert_eq!(serde_json::to_string(&index)?, r#"["station","measured"]"#);
/// assert_eq!(
///     serde_json::to_string(&TableIndex::from("station"))?,
///     r#"["station"]"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct TableIndex(List<FieldRef>);

// No derive can make a list from a single name.
impl From<&str> for TableIndex {
    fn from(field: &str) -> TableIndex {
        TableIndex([field].into())
    }
}

// No derive can convert the names as well.
impl<F: Into<FieldRef>, const N: usize> From<[F; N]> for TableIndex {
    fn from(fields: [F; N]) -> TableIndex {
        TableIndex(fields.into())
    }
}

// No derive can convert the names as well.
impl<F: Into<FieldRef>> From<Vec<F>> for TableIndex {
    fn from(fields: Vec<F>) -> TableIndex {
        TableIndex(fields.into())
    }
}
