//! Whether a record is in use.

use serde::{Deserialize, Serialize};

/// Whether a record is in use.
///
/// The enum is `#[non_exhaustive]` because a plugin can keep records in states of its own, which end up in
/// [`Other`](Self::Other).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum State {
    /// The record is in use.
    #[default]
    Active,
    /// The dataset isn't finished. Lists and searches leave it out.
    Draft,
    /// The user was invited and hasn't chosen a password yet.
    Pending,
    /// The record is deleted. CKAN keeps it until a sysadmin purges it.
    Deleted,
    /// Any other state, as the site names it.
    #[serde(untagged)]
    Other(String),
}

#[cfg(test)]
mod tests {
    use crate::model::{RawJson, State};

    #[test]
    fn a_state_is_read_and_written_as_ckan_names_it() {
        for (state, text) in [
            (State::Active, r#""active""#),
            (State::Draft, r#""draft""#),
            (State::Pending, r#""pending""#),
            (State::Deleted, r#""deleted""#),
            (State::Other("in-review".to_owned()), r#""in-review""#),
        ] {
            assert_eq!(serde_json::to_string(&state).unwrap(), text);
            assert_eq!(serde_json::from_str::<State>(text).unwrap(), state);
            assert_eq!(text.parse::<RawJson>().unwrap().read::<State>().unwrap(), state);
        }
    }
}
