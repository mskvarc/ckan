//! `group_package_show`: the datasets of a group.

use crate::model::{Dataset, GroupRef};

operation! {
    /// Lists a group's public datasets.
    ///
    /// Calls the `group_package_show` action, which runs a search. To get all of them, page by page, run a search of
    /// your own.
    ///
    /// ```
    /// use ckan::http::operation::GroupPackageShow;
    ///
    /// let show = GroupPackageShow::builder("water").limit(100).build();
    /// # let _ = show;
    /// ```
    GroupPackageShow, GroupPackageShowBuilder: "group_package_show" -> Vec<Dataset>;
    start {
        /// The group.
        id: GroupRef,
    }
    optional {
        /// The most datasets to return, 10 by default. Sites have their own limit, usually 1000, and don't tell you
        /// when they cut the list short because of it.
        limit: u32,
    }
}
