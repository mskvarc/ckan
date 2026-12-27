//! The users of a group, as you send them.

use crate::model::{Capacity, List, UserRef};
use serde::Serialize;

/// A user of a group or an organization as you send it: who they are, and their role.
///
/// You make one from those two. If CKAN can't find the user, it silently leaves them out.
///
/// ```
/// use ckan::model::{Capacity, MemberDraft};
///
/// let member = MemberDraft::from(("ada", Capacity::Editor));
/// assert_eq!(
///     serde_json::to_string(&member)?,
///     r#"{"name":"ada","capacity":"editor"}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct MemberDraft {
    /// The user.
    name: UserRef,
    /// The role. There's always one, because CKAN makes a user without a role `public`, which isn't a role.
    capacity: Capacity,
}

// No derive can make a member from the user and the role.
impl<U: Into<UserRef>> From<(U, Capacity)> for MemberDraft {
    fn from((user, capacity): (U, Capacity)) -> MemberDraft {
        MemberDraft { name: user.into(), capacity }
    }
}

/// What an update does with the users of a group or an organization.
///
/// The enum is exhaustive: there's nothing else you can do with them.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(untagged)]
pub enum Members {
    /// They stay as they are. This needs CKAN 2.12, because an older site removes them instead, admins included.
    Keep,
    /// The group ends up with these users and no others.
    Replace(List<MemberDraft>),
}

impl Members {
    /// Returns whether the users stay as they are.
    #[must_use]
    pub const fn is_keep(&self) -> bool {
        matches!(self, Self::Keep)
    }
}

// No derive can convert everything a list can be made from.
impl<I> From<I> for Members
where
    List<MemberDraft>: From<I>,
{
    fn from(members: I) -> Members {
        Members::Replace(members.into())
    }
}
