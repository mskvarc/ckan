//! `organization_show`: one organization.

use crate::model::{Organization, OrganizationRef};

operation! {
    /// Shows an organization with its users, parents and extra fields, and how many datasets and followers it has.
    ///
    /// Calls the `organization_show` action. It shows a deleted organization too, if you're allowed to read it.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationShow;
    ///
    /// let show = OrganizationShow::builder("environment-agency")
    ///     .include_datasets()
    ///     .without_users()
    ///     .build();
    /// # let _ = show;
    /// ```
    OrganizationShow, OrganizationShowBuilder: "organization_show" -> Organization;
    start {
        /// The organization.
        id: OrganizationRef,
    }
    optional {
        /// Returns the organization's first datasets in [`packages`](crate::model::Organization::packages), 10 unless
        /// the site is configured differently. On CKAN 2.10 they come without their resources, tags, groups and extra
        /// fields. A search returns all of them.
        #[builder(with = || true)]
        include_datasets: bool,
        /// Counts the organization's datasets. CKAN does this by default, and always when it returns the datasets.
        #[switch(dataset_count, without_dataset_count, IncludeDatasetCount, SetIncludeDatasetCount)]
        include_dataset_count: bool,
        /// Returns the organization's extra fields. CKAN does this by default.
        #[switch(extras, without_extras, IncludeExtras, SetIncludeExtras)]
        include_extras: bool,
        /// Returns the organization's users. CKAN does this by default. A site that hides its users from the public
        /// returns them only when you ask for them, and then refuses the call if you have no role in the organization.
        /// CKAN has announced that after 2.12 you'll need to ask on every site.
        #[switch(users, without_users, IncludeUsers, SetIncludeUsers)]
        include_users: bool,
        /// Returns the organization's parents: the organizations above it. CKAN does this by default.
        #[switch(groups, without_groups, IncludeGroups, SetIncludeGroups)]
        include_groups: bool,
        /// Counts the organization's followers. CKAN does this by default, and returns 0 if you turn it off.
        #[switch(followers, without_followers, IncludeFollowers, SetIncludeFollowers)]
        include_followers: bool,
        /// Counts the organization's users in [`member_count`](crate::model::Organization::member_count). Needs CKAN
        /// 2.11: an older site silently ignores this.
        #[since(2, 11, Misreads)]
        #[builder(with = || true)]
        include_member_count: bool,
    }
}
