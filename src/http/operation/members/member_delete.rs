//! `member_delete`: taking a record out of a group.

use crate::model::{AnyGroupRef, MemberType, RecordRef};

operation! {
    /// Takes a record of any kind out of a group or an organization.
    ///
    /// Calls the `member_delete` action, which is open to the group's admins. It also succeeds for a record that isn't
    /// in the group.
    ///
    /// ```
    /// use ckan::{http::operation::MemberDelete, model::MemberType};
    ///
    /// let delete = MemberDelete::builder("water", "air-quality-2025")
    ///     .object_type(MemberType::Package)
    ///     .build();
    /// # let _ = delete;
    /// ```
    MemberDelete, MemberDeleteBuilder: "member_delete" -> ();
    start {
        /// The group or the organization.
        id: AnyGroupRef,
        /// The record.
        object: RecordRef,
    }
    required {
        /// The kind of record.
        object_type: MemberType,
    }
}
