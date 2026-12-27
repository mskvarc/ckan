//! `package_show`: one dataset.

use crate::model::{Dataset, DatasetRef};

operation! {
    /// Shows a dataset with its resources.
    ///
    /// Calls the `package_show` action. A deleted dataset is shown to people who may edit it.
    ///
    /// CKAN answers from its search index. If a change doesn't update the index, you won't see it until something else
    /// does. That's the case for a new relationship on every release, and for what `package_owner_org_update` does on
    /// CKAN 2.12.2.
    ///
    /// ```
    /// use ckan::http::operation::{Operation, PackageShow};
    ///
    /// let show = PackageShow::builder("air-quality-2025").build();
    /// assert_eq!(show.action().as_str(), "package_show");
    /// ```
    PackageShow, PackageShowBuilder: "package_show" -> Dataset;
    start {
        /// The dataset.
        id: DatasetRef,
    }
    optional {
        /// Shows the dataset with CKAN's own fields instead of the ones that a plugin of the site defines.
        #[builder(with = || true)]
        use_default_schema: bool,
        /// Adds the data that plugins keep with the dataset. CKAN does this only for a sysadmin, and silently leaves
        /// the data out for anyone else.
        #[builder(with = || true)]
        include_plugin_data: bool,
    }
}
