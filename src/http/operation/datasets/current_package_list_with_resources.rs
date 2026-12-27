//! `current_package_list_with_resources`: the datasets that changed last.

use crate::model::Dataset;

operation! {
    /// Lists the datasets with their resources, the most recently changed first.
    ///
    /// Calls the `current_package_list_with_resources` action, which returns 10 datasets unless you set a limit. A
    /// sysadmin gets the private ones too. To get every dataset, use a search that is [paged](crate::client::Pages).
    ///
    /// ```
    /// use ckan::http::operation::CurrentPackageListWithResources;
    ///
    /// let latest = CurrentPackageListWithResources::builder().limit(20).build();
    /// # let _ = latest;
    /// ```
    CurrentPackageListWithResources, CurrentPackageListWithResourcesBuilder: "current_package_list_with_resources" -> Vec<Dataset>;
    optional {
        /// The most datasets to return. Sites have their own limit, usually 1000.
        limit: u32,
        /// How many datasets to skip at the start.
        offset: u32,
    }
}
