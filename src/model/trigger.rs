//! The triggers of a table.

use crate::model::{FunctionName, OtherFields};
use serde::{Deserialize, Serialize};

/// A function the database calls for each record of a table before adding or changing it.
///
/// You make one from the name of a function that takes no arguments and returns `trigger`.
///
/// ```
/// use ckan::model::Trigger;
///
/// let trigger = Trigger::from("trim_station");
/// assert_eq!(
///     serde_json::to_string(&trigger)?,
///     r#"{"function":"trim_station"}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Trigger {
    /// The function.
    pub function: FunctionName,
    /// When the function is called, which CKAN says in its answer. No release has another option.
    #[serde(flatten)]
    pub other: OtherFields,
}

// No derive can make a trigger from the name of its function.
impl<N: Into<FunctionName>> From<N> for Trigger {
    fn from(function: N) -> Trigger {
        Trigger {
            function: function.into(),
            other: OtherFields::default(),
        }
    }
}
