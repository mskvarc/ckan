//! `package_activity_list`: what happened to a dataset.

use crate::model::{Activity, ActivityType, DatasetRef, List};

activity_list! {
    /// Lists what happened to a dataset, latest first.
    ///
    /// Calls the `package_activity_list` action. You need to be allowed to see the dataset's activities, which everyone
    /// is unless the site is configured differently. From a client's handle, the builder also has `pages()`, which
    /// returns all of them.
    ///
    /// ```
    /// use ckan::http::operation::PackageActivityList;
    ///
    /// let list = PackageActivityList::builder("air-quality-2025")
    ///     .activity_types(["changed package"])
    ///     .limit(10)
    ///     .build();
    /// # let _ = list;
    /// ```
    PackageActivityList, PackageActivityListBuilder: "package_activity_list";
    start {
        /// The dataset.
        id: DatasetRef,
    }
    optional {
        /// Only activities of these types. An empty list means no condition. CKAN refuses this together with
        /// `exclude_activity_types`.
        #[builder(into)]
        activity_types: List<ActivityType>,
        /// Only activities of types other than these.
        #[builder(into)]
        exclude_activity_types: List<ActivityType>,
        /// Also returns activities of users the site hides, such as its own programs. This is for sysadmins, and CKAN
        /// ignores it for anyone else.
        #[builder(with = || true)]
        include_hidden_activity: bool,
    }
}
