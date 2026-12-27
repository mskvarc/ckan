//! `member_roles_list`: the roles users can have in a group.

use crate::model::{GroupType, MemberRole};

operation! {
    /// Lists the roles users can have, each with its name in the site's language.
    ///
    /// Calls the `member_roles_list` action, which is open to everyone.
    ///
    /// ```
    /// use ckan::http::operation::MemberRolesList;
    ///
    /// let list = MemberRolesList::builder().group_type("group").build();
    /// # let _ = list;
    /// ```
    MemberRolesList, MemberRolesListBuilder: "member_roles_list" -> Vec<MemberRole>;
    optional {
        /// The type of group, `organization` by default. For `group`, CKAN leaves out the editor role, and for any
        /// other type it returns all roles.
        #[builder(into)]
        group_type: GroupType,
    }
}
