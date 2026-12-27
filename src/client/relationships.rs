//! Calls for working with relationships between datasets.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        PackageRelationshipCreate,
        PackageRelationshipDelete,
        PackageRelationshipUpdate,
        PackageRelationshipsList,
        builders::{PackageRelationshipCreateBuilder, PackageRelationshipDeleteBuilder, PackageRelationshipUpdateBuilder, PackageRelationshipsListBuilder},
    },
    model::DatasetRef,
};

/// Calls for working with relationships between datasets, from [`Client::relationships`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     model::RelationshipType,
/// };
///
/// async fn relate<T: Transport>(client: &Client<T>) -> Result<()> {
///     let relationships = client.relationships();
///     relationships
///         .create()
///         .subject("air-quality-2025")
///         .relationship_type(RelationshipType::DependsOn)
///         .object("stations")
///         .send()
///         .await?;
///     for relationship in relationships.list("air-quality-2025").send().await? {
///         println!(
///             "{:?} {}",
///             relationship.relationship_type, relationship.object
///         );
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Relationships<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Relationships<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Relationships<'c, T, M> {
        Relationships { client }
    }

    /// Lists a dataset's relationships: `package_relationships_list`.
    ///
    /// If you ask for one type and there are none, you get a `NotFound` error.
    pub fn list(&self, dataset: impl Into<DatasetRef>) -> PackageRelationshipsListBuilder<&'c Client<T, M>> {
        PackageRelationshipsList::by(self.client, dataset)
    }

    /// Relates a dataset to another: `package_relationship_create`.
    ///
    /// The next patch of either dataset, or of one of its resources, removes the relationship. If the two had the same
    /// relationship before, CKAN saves it and then answers with an `Internal` error. [`PackageRelationshipCreate`] has
    /// the details.
    pub fn create(&self) -> PackageRelationshipCreateBuilder<&'c Client<T, M>> {
        PackageRelationshipCreate::by(self.client)
    }

    /// Changes a relationship's comment: `package_relationship_update`.
    ///
    /// If the comment is different from the old one, CKAN saves it and then answers with an `Internal` error.
    pub fn update(&self) -> PackageRelationshipUpdateBuilder<&'c Client<T, M>> {
        PackageRelationshipUpdate::by(self.client)
    }

    /// Removes a relationship: `package_relationship_delete`.
    pub fn delete(&self) -> PackageRelationshipDeleteBuilder<&'c Client<T, M>> {
        PackageRelationshipDelete::by(self.client)
    }
}
