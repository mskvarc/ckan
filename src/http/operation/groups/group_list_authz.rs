//! `group_list_authz`: the groups you may add datasets to.

use crate::model::Group;

operation! {
    /// Lists the groups you may add datasets to: all of them if you're a sysadmin, otherwise those you have a role in.
    ///
    /// Calls the `group_list_authz` action. An anonymous call gets an empty list.
    ///
    /// ```
    /// use ckan::http::operation::GroupListAuthz;
    ///
    /// let list = GroupListAuthz::builder().am_member().build();
    /// # let _ = list;
    /// ```
    GroupListAuthz, GroupListAuthzBuilder: "group_list_authz" -> Vec<Group>;
    optional {
        /// Only groups you have a role in, even if you're a sysadmin.
        #[builder(with = || true)]
        am_member: bool,
        /// Counts each group's datasets. Needs CKAN 2.11: an older site silently ignores this and always counts them.
        #[since(2, 11, Misreads)]
        #[builder(with = || true)]
        include_dataset_count: bool,
        /// Counts each group's users. Needs CKAN 2.11: an older site silently ignores this.
        #[since(2, 11, Misreads)]
        #[builder(with = || true)]
        include_member_count: bool,
    }
}
