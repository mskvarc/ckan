//! `package_list`: the names of the datasets.

use crate::model::DatasetName;

operation! {
    /// Lists the names of all public datasets, sorted.
    ///
    /// Calls the `package_list` action, which returns all of them unless you set a limit.
    ///
    /// ```
    /// use ckan::http::operation::PackageList;
    ///
    /// let page = PackageList::builder().limit(100).offset(200).build();
    /// # let _ = page;
    /// ```
    PackageList, PackageListBuilder: "package_list" -> Vec<DatasetName>;
    optional {
        /// The most names to return.
        limit: u32,
        /// How many names to skip at the start.
        offset: u32,
    }
}
