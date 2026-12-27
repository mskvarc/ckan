//! `member_list`: what belongs to a group.

use crate::model::{AnyGroupRef, Capacity, MemberRow, MemberType};

operation! {
    /// Lists what belongs to a group or an organization: users, datasets and parents.
    ///
    /// Calls the `member_list` action. You need to be allowed to see the group.
    ///
    /// ```
    /// use ckan::{http::operation::MemberList, model::{Capacity, MemberType}};
    ///
    /// let admins = MemberList::builder("environment-agency")
    ///     .object_type(MemberType::User)
    ///     .capacity(Capacity::Admin)
    ///     .build();
    /// # let _ = admins;
    /// ```
    MemberList, MemberListBuilder: "member_list" -> Vec<MemberRow>;
    start {
        /// The group or the organization.
        id: AnyGroupRef,
    }
    optional {
        /// Only records of this kind.
        object_type: MemberType,
        /// Only records with this capacity in the group.
        capacity: Capacity,
    }
}
