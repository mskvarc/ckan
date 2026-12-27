//! Where the next page of a table starts.

use crate::model::RawJson;
use serde::{Deserialize, Serialize};

/// Where the next page of a table starts, as sites report it from CKAN 2.12 on.
///
/// It's a condition on `_id`, the number CKAN gives to each record, and it becomes a filter for the next search. In a
/// large table that's faster than skipping the records of the earlier pages.
///
/// ```
/// use ckan::{model::NextPage, query::filter::Filter};
///
/// let next: NextPage = serde_json::from_str(r#"{"_id": {"gt": 400}}"#)?;
/// assert_eq!(Filter::from(next).to_string(), r#"{"_id":{"gt":400}}"#);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NextPage {
    /// The condition on the number.
    #[serde(rename = "_id")]
    pub(crate) id: PageStart,
}

/// The number the next page starts after.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum PageStart {
    /// The next page has larger numbers.
    #[serde(rename = "gt")]
    Above(RawJson),
    /// The next page has smaller numbers.
    #[serde(rename = "lt")]
    Below(RawJson),
}
