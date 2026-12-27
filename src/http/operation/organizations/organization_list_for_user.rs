//! `organization_list_for_user`: the organizations of a user.

use crate::model::{Organization, Permission, UserRef};

operation! {
    /// Lists the organizations where a user has a permission, each with the user's role in
    /// [`capacity`](crate::model::Organization::capacity).
    ///
    /// Calls the `organization_list_for_user` action. An anonymous call gets an empty list, and a sysadmin gets every
    /// organization, each as an admin. An admin also has that role in every organization below their own, unless the
    /// site is configured differently.
    ///
    /// ```
    /// use ckan::{http::operation::OrganizationListForUser, model::Permission};
    ///
    /// let list = OrganizationListForUser::builder()
    ///     .permission(Permission::CreateDataset)
    ///     .build();
    /// # let _ = list;
    /// ```
    OrganizationListForUser, OrganizationListForUserBuilder: "organization_list_for_user" -> Vec<Organization>;
    optional {
        /// The user. By default, that's you.
        #[builder(into)]
        id: UserRef,
        /// What the user may do there. The default is [`Permission::ManageGroup`], which every role allows. An admin
        /// has every permission, even one that CKAN doesn't know.
        permission: Permission,
        /// Counts each organization's datasets.
        #[builder(with = || true)]
        include_dataset_count: bool,
        /// Counts each organization's users. Needs CKAN 2.11: an older site silently ignores this.
        #[since(2, 11, Misreads)]
        #[builder(with = || true)]
        include_member_count: bool,
    }
}
