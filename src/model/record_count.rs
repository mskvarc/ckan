//! When a site counts the records of a table.

use serde::{Serialize, Serializer};

/// When a site counts the records of a table that a call changes.
///
/// CKAN 2.12 keeps the number, and a search without conditions returns it as its total. An older site counts for every
/// search and uses the number only for estimates, so a wrong one does no harm there. `datastore_info` always counts.
///
/// If you don't choose, CKAN 2.12 does what [`Background`](Self::Background) does, and an older site does what
/// [`Skip`](Self::Skip) does.
///
/// The enum is exhaustive: CKAN has no other choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecordCount {
    /// Nobody counts for this call. CKAN 2.12 forgets the number and counts again for the next search that needs it.
    /// Use this for all but the last of several calls.
    Skip,
    /// The site counts before it answers.
    ///
    /// **CKAN 2.12.2 keeps an old number instead**: if it already knows one, it takes that for the new one, and
    /// searches go on returning it as their total until another call changes the table. Use another choice on that
    /// release.
    Now,
    /// A background job counts a short time later, so the site needs a worker. The first search before that counts too.
    /// Needs CKAN 2.12: an older site silently treats it as [`Skip`](Self::Skip).
    Background,
}

// No derive can write some variants as a yes or no and another as text.
impl Serialize for RecordCount {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Skip => serializer.serialize_bool(false),
            Self::Now => serializer.serialize_bool(true),
            Self::Background => serializer.serialize_str("background"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::RecordCount;

    #[test]
    fn a_choice_is_a_yes_or_no_or_a_text() {
        let written = [RecordCount::Skip, RecordCount::Now, RecordCount::Background].map(|count| serde_json::to_string(&count).unwrap());
        assert_eq!(written, ["false", "true", r#""background""#]);
    }
}
