//! Calls for working with resource views.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        PackageCreateDefaultResourceViews,
        ResourceCreateDefaultResourceViews,
        ResourceViewClear,
        ResourceViewClearAll,
        ResourceViewCreate,
        ResourceViewDelete,
        ResourceViewList,
        ResourceViewReorder,
        ResourceViewShow,
        ResourceViewUpdate,
        builders::{
            PackageCreateDefaultResourceViewsBuilder,
            ResourceCreateDefaultResourceViewsBuilder,
            ResourceViewClearAllBuilder,
            ResourceViewClearBuilder,
            ResourceViewCreateBuilder,
            ResourceViewDeleteBuilder,
            ResourceViewListBuilder,
            ResourceViewReorderBuilder,
            ResourceViewShowBuilder,
            ResourceViewUpdateBuilder,
        },
    },
    model::{Dataset, RecordId, Resource, ViewType},
};

/// Calls for working with resource views, from [`Client::resource_views`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, Transport};
///
/// async fn show_as_text<T: Transport>(client: &Client<T>) -> Result<()> {
///     let view = client
///         .resource_views()
///         .create("a1b2")
///         .title("As text")
///         .view_type("text_view")
///         .send()
///         .await?;
///     println!("{}", view.id);
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ResourceViews<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> ResourceViews<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> ResourceViews<'c, T, M> {
        ResourceViews { client }
    }

    /// Shows a view: `resource_view_show`.
    pub fn show(&self, view: impl Into<RecordId>) -> ResourceViewShowBuilder<&'c Client<T, M>> {
        ResourceViewShow::by(self.client, view)
    }

    /// Lists a resource's views: `resource_view_list`.
    pub fn list(&self, resource: impl Into<RecordId>) -> ResourceViewListBuilder<&'c Client<T, M>> {
        ResourceViewList::by(self.client, resource)
    }

    /// Adds a view to a resource: `resource_view_create`.
    pub fn create(&self, resource: impl Into<RecordId>) -> ResourceViewCreateBuilder<&'c Client<T, M>> {
        ResourceViewCreate::by(self.client, resource)
    }

    /// Changes a view: `resource_view_update`. The view loses its whole configuration unless you send it again.
    pub fn update(&self, view: impl Into<RecordId>) -> ResourceViewUpdateBuilder<&'c Client<T, M>> {
        ResourceViewUpdate::by(self.client, view)
    }

    /// Changes the order of a resource's views: `resource_view_reorder`.
    pub fn reorder(&self, resource: impl Into<RecordId>) -> ResourceViewReorderBuilder<&'c Client<T, M>> {
        ResourceViewReorder::by(self.client, resource)
    }

    /// Removes a view: `resource_view_delete`.
    pub fn delete(&self, view: impl Into<RecordId>) -> ResourceViewDeleteBuilder<&'c Client<T, M>> {
        ResourceViewDelete::by(self.client, view)
    }

    /// Removes every view of one type from the whole site: `resource_view_clear`. Sysadmins only.
    pub fn clear(&self, view_type: impl Into<ViewType>) -> ResourceViewClearBuilder<&'c Client<T, M>> {
        ResourceViewClear::by(self.client, view_type)
    }

    /// Removes every view from the whole site: `resource_view_clear` without a type. Sysadmins only.
    pub fn clear_all(&self) -> ResourceViewClearAllBuilder<&'c Client<T, M>> {
        ResourceViewClearAll::by(self.client)
    }

    /// Creates the usual views for a resource: `resource_create_default_resource_views`.
    pub fn resource_create_default<'a>(&self, resource: &'a Resource) -> ResourceCreateDefaultResourceViewsBuilder<'a, &'c Client<T, M>> {
        ResourceCreateDefaultResourceViews::by(self.client, resource)
    }

    /// Creates the usual views for all of a dataset's resources: `package_create_default_resource_views`.
    pub fn package_create_default<'a>(&self, dataset: &'a Dataset) -> PackageCreateDefaultResourceViewsBuilder<'a, &'c Client<T, M>> {
        PackageCreateDefaultResourceViews::by(self.client, dataset)
    }
}
