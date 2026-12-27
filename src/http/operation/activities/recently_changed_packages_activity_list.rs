//! `recently_changed_packages_activity_list`: what happened to all datasets.

use crate::{http::operation::activities::activity, model::Activity};

operation! {
    /// Lists what happened to the datasets of the site that you may see, latest first.
    ///
    /// Calls the `recently_changed_packages_activity_list` action, which is open to everyone. From a client's handle,
    /// the builder also has `pages()`, which returns all of them.
    ///
    /// ```
    /// use ckan::http::operation::RecentlyChangedPackagesActivityList;
    ///
    /// let list = RecentlyChangedPackagesActivityList::builder().limit(10).build();
    /// # let _ = list;
    /// ```
    RecentlyChangedPackagesActivityList, RecentlyChangedPackagesActivityListBuilder: "recently_changed_packages_activity_list" -> Vec<Activity>;
    optional {
        /// The most activities to return: 31, unless the site is configured differently. Sites have their own limit,
        /// usually 100, and don't tell you when they cut the list short because of it. With 0 you get all of them.
        limit: u32,
        /// How many activities to skip at the start.
        offset: u32,
    }
    requirement |_call| activity();
}

activity_pages!(RecentlyChangedPackagesActivityList, RecentlyChangedPackagesActivityListBuilder);
