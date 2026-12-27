//! How many values of a field a search returns.

use serde::{Serialize, Serializer};

/// How many values of each field a search returns.
///
/// A number is the most values to return. CKAN returns 50 by default.
///
/// ```
/// use ckan::model::FacetLimit;
///
/// assert_eq!(serde_json::to_string(&FacetLimit::from(10))?, "10");
/// assert_eq!(serde_json::to_string(&FacetLimit::Unlimited)?, "-1");
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The enum is exhaustive: Solr has no other limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FacetLimit {
    /// All values.
    Unlimited,
    /// At most this many.
    AtMost(u32),
}

// No derive can convert just one variant.
impl From<u32> for FacetLimit {
    fn from(values: u32) -> FacetLimit {
        FacetLimit::AtMost(values)
    }
}

// No derive can write a variant without data as a number.
impl Serialize for FacetLimit {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unlimited => serializer.serialize_i32(-1),
            Self::AtMost(values) => serializer.serialize_u32(*values),
        }
    }
}
