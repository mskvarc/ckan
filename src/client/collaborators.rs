//! Calls for working with a dataset's collaborators.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        PackageCollaboratorCreate,
        PackageCollaboratorDelete,
        PackageCollaboratorList,
        PackageCollaboratorListForUser,
        builders::{PackageCollaboratorCreateBuilder, PackageCollaboratorDeleteBuilder, PackageCollaboratorListBuilder, PackageCollaboratorListForUserBuilder},
    },
    model::{DatasetRef, UserRef},
};

/// Calls for working with a dataset's collaborators, from [`Client::collaborators`].
///
/// Each one is a builder that ends with `send()`.
///
/// A collaborator has a role in one dataset, whatever they are in the dataset's organization. The site has to be
/// configured to allow collaborators.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     model::Capacity,
/// };
///
/// async fn share<T: Transport>(client: &Client<T>) -> Result<()> {
///     let collaborators = client.collaborators();
///     collaborators
///         .create("air-quality-2025", "ada")
///         .capacity(Capacity::Editor)
///         .send()
///         .await?;
///     for collaborator in collaborators.list("air-quality-2025").send().await? {
///         println!("{} {}", collaborator.user_id, collaborator.capacity);
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Collaborators<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Collaborators<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Collaborators<'c, T, M> {
        Collaborators { client }
    }

    /// Lists a dataset's collaborators: `package_collaborator_list`.
    pub fn list(&self, dataset: impl Into<DatasetRef>) -> PackageCollaboratorListBuilder<&'c Client<T, M>> {
        PackageCollaboratorList::by(self.client, dataset)
    }

    /// Lists the datasets a user is a collaborator of: `package_collaborator_list_for_user`.
    pub fn list_for_user(&self, user: impl Into<UserRef>) -> PackageCollaboratorListForUserBuilder<&'c Client<T, M>> {
        PackageCollaboratorListForUser::by(self.client, user)
    }

    /// Makes a user a collaborator of a dataset, or changes a collaborator's role: `package_collaborator_create`.
    pub fn create(&self, dataset: impl Into<DatasetRef>, user: impl Into<UserRef>) -> PackageCollaboratorCreateBuilder<&'c Client<T, M>> {
        PackageCollaboratorCreate::by(self.client, dataset, user)
    }

    /// Takes a collaborator's role away: `package_collaborator_delete`.
    pub fn delete(&self, dataset: impl Into<DatasetRef>, user: impl Into<UserRef>) -> PackageCollaboratorDeleteBuilder<&'c Client<T, M>> {
        PackageCollaboratorDelete::by(self.client, dataset, user)
    }
}
