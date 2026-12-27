//! `member_create`: adding a record to a group.

use crate::model::{AnyGroupRef, Capacity, MemberType, Membership, RecordRef};

operation! {
    /// Adds a record of any kind to a group or an organization, or changes its capacity there.
    ///
    /// Calls the `member_create` action, which is open to the group's admins. `group_member_create` and
    /// `organization_member_create` do the same for users, and also check the role.
    ///
    /// ```
    /// use ckan::{http::operation::MemberCreate, model::{Capacity, MemberType}};
    ///
    /// let create = MemberCreate::builder("water", "air-quality-2025")
    ///     .object_type(MemberType::Package)
    ///     .capacity(Capacity::Public)
    ///     .build();
    /// # let _ = create;
    /// ```
    MemberCreate, MemberCreateBuilder: "member_create" -> Membership;
    start {
        /// The group or the organization.
        id: AnyGroupRef,
        /// The record.
        object: RecordRef,
    }
    required {
        /// The kind of record.
        object_type: MemberType,
        /// What the record is in the group: a role for a user, and [`Capacity::Public`] for anything else. CKAN takes
        /// any text, even one that isn't a role.
        capacity: Capacity,
    }
}
