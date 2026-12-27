//! `resource_create_default_resource_views`: the default views of a resource.

use crate::model::{Dataset, Resource, ResourceView};

operation! {
    /// Creates the views the site is configured to give a resource, where they're missing.
    ///
    /// Calls the `resource_create_default_resource_views` action. You need to be allowed to edit the dataset. CKAN does
    /// this by itself when a resource is created. The call returns the views it created.
    ///
    /// ```
    /// use ckan::{http::operation::ResourceCreateDefaultResourceViews, model::Resource};
    ///
    /// fn views_of(resource: &Resource) -> ResourceCreateDefaultResourceViews<'_> {
    ///     ResourceCreateDefaultResourceViews::builder(resource).build()
    /// }
    /// # let _ = views_of;
    /// ```
    ResourceCreateDefaultResourceViews<'a>, ResourceCreateDefaultResourceViewsBuilder: "resource_create_default_resource_views" -> Vec<ResourceView>;
    start {
        /// The resource, as the site returned it.
        resource: &'a Resource,
    }
    optional {
        /// The resource's dataset. If you don't give it, CKAN looks it up.
        package: &'a Dataset,
        /// Creates the views that show a `DataStore` table instead of the ones that show a file.
        #[builder(with = || true)]
        create_datastore_views: bool,
    }
}
