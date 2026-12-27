//! `group_show`: one group.

use crate::model::{Group, GroupRef};

operation! {
    /// Shows a group with its users, parents and extra fields, and how many datasets and followers it has.
    ///
    /// Calls the `group_show` action. It shows a deleted group too, if you're allowed to read it.
    ///
    /// ```
    /// use ckan::http::operation::GroupShow;
    ///
    /// let show = GroupShow::builder("water")
    ///     .include_datasets()
    ///     .without_users()
    ///     .build();
    /// # let _ = show;
    /// ```
    GroupShow, GroupShowBuilder: "group_show" -> Group;
    start {
        /// The group.
        id: GroupRef,
    }
    optional {
        /// Returns the group's first datasets in [`packages`](crate::model::Group::packages), 10 unless the site is
        /// configured differently. On CKAN 2.10 they come without their resources, tags, groups and extra fields.
        /// `group_package_show` takes a limit, and a search returns all of them.
        #[builder(with = || true)]
        include_datasets: bool,
        /// Counts the group's datasets. CKAN does this by default, and always when it returns the datasets.
        #[switch(dataset_count, without_dataset_count, IncludeDatasetCount, SetIncludeDatasetCount)]
        include_dataset_count: bool,
        /// Returns the group's extra fields. CKAN does this by default.
        #[switch(extras, without_extras, IncludeExtras, SetIncludeExtras)]
        include_extras: bool,
        /// Returns the group's users. CKAN does this by default. A site that hides its users from the public returns
        /// them only when you ask for them, and then refuses the call if you have no role in the group. CKAN has
        /// announced that after 2.12 you'll need to ask on every site.
        #[switch(users, without_users, IncludeUsers, SetIncludeUsers)]
        include_users: bool,
        /// Returns the group's parents: the groups above it. CKAN does this by default.
        #[switch(groups, without_groups, IncludeGroups, SetIncludeGroups)]
        include_groups: bool,
        /// Counts the group's followers. CKAN does this by default, and returns 0 if you turn it off.
        #[switch(followers, without_followers, IncludeFollowers, SetIncludeFollowers)]
        include_followers: bool,
        /// Counts the group's users in [`member_count`](crate::model::Group::member_count). Needs CKAN 2.11: an older
        /// site silently ignores this.
        #[since(2, 11, Misreads)]
        #[builder(with = || true)]
        include_member_count: bool,
    }
}
