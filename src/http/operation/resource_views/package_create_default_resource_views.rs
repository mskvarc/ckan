//! `package_create_default_resource_views`: the default views of all of a dataset's resources.

use crate::model::{Dataset, ResourceView};

operation! {
    /// Creates the views the site is configured to give a dataset's resources, where they're missing.
    ///
    /// Calls the `package_create_default_resource_views` action. You need to be allowed to edit the dataset. CKAN does
    /// this by itself when a resource is created. The call returns the views it created.
    ///
    /// ```
    /// use ckan::{http::operation::PackageCreateDefaultResourceViews, model::Dataset};
    ///
    /// fn views_of(dataset: &Dataset) -> PackageCreateDefaultResourceViews<'_> {
    ///     PackageCreateDefaultResourceViews::builder(dataset).build()
    /// }
    /// # let _ = views_of;
    /// ```
    PackageCreateDefaultResourceViews<'a>, PackageCreateDefaultResourceViewsBuilder: "package_create_default_resource_views" -> Vec<ResourceView>;
    start {
        /// The dataset, as the site returned it.
        package: &'a Dataset,
    }
    optional {
        /// Creates the views that show a `DataStore` table instead of the ones that show a file.
        #[builder(with = || true)]
        create_datastore_views: bool,
    }
}
