//! Why a record from a site can't become a draft.

/// A record came without one of its lists, so no draft can say what the record has.
///
/// A draft has every list of its record, and an update removes whatever the draft leaves out. But a site doesn't return
/// every list with every call. If a record came without one, its draft would have an empty list instead, and the next
/// update would remove what the record really has.
///
/// ```
/// use ckan::model::{Group, GroupDraft, IncompleteRecord};
///
/// // A group as a list returns it, without its parents and its extra fields.
/// let listed: Group =
///     serde_json::from_str(r#"{"id": "1f6e", "name": "water", "type": "group"}"#)?;
/// assert_eq!(GroupDraft::try_from(listed), Err(IncompleteRecord::Parents));
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The enum is `#[non_exhaustive]` because a later release can return a record without another of its lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum IncompleteRecord {
    /// A group or an organization came without its parents. `group_show` and `organization_show` return them by
    /// default, but a list of groups or organizations doesn't.
    #[error("the record came without its parents")]
    Parents,
    /// A group or an organization came without its extra fields. `group_show` and `organization_show` return them by
    /// default.
    #[error("the record came without its further fields")]
    Extras,
}
