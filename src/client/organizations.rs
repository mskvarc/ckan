//! Calls for working with organizations.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        OrganizationAutocomplete,
        OrganizationCreate,
        OrganizationDelete,
        OrganizationList,
        OrganizationListAllFields,
        OrganizationListForUser,
        OrganizationMemberCreate,
        OrganizationMemberDelete,
        OrganizationPatch,
        OrganizationPurge,
        OrganizationShow,
        OrganizationUpdate,
        builders::{
            OrganizationAutocompleteBuilder,
            OrganizationCreateBuilder,
            OrganizationDeleteBuilder,
            OrganizationListAllFieldsBuilder,
            OrganizationListBuilder,
            OrganizationListForUserBuilder,
            OrganizationMemberCreateBuilder,
            OrganizationMemberDeleteBuilder,
            OrganizationPatchBuilder,
            OrganizationPurgeBuilder,
            OrganizationShowBuilder,
            OrganizationUpdateBuilder,
        },
    },
    model::{OrganizationChanges, OrganizationDraft, OrganizationRef, UserRef},
};

/// Calls for working with organizations, from [`Client::organizations`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     model::{Capacity, OrganizationChanges, OrganizationDraft},
/// };
///
/// async fn found<T: Transport>(client: &Client<T>) -> Result<()> {
///     let organizations = client.organizations();
///     let draft = OrganizationDraft::builder()
///         .name("environment-agency")
///         .title("Environment Agency")
///         .build()?;
///     let created = organizations.create(&draft).send().await?;
///     organizations
///         .member_create(&created.id, "ada")
///         .role(Capacity::Editor)
///         .send()
///         .await?;
///
///     let changes = OrganizationChanges::builder()
///         .description("Watches over the air.")
///         .build()?;
///     organizations.patch(created.id, &changes).send().await?;
///
///     for name in organizations.list().pages().try_collect().await? {
///         println!("{name}");
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Organizations<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Organizations<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Organizations<'c, T, M> {
        Organizations { client }
    }

    /// Lists the organizations' names: `organization_list`. `pages()` returns all of them.
    pub fn list(&self) -> OrganizationListBuilder<&'c Client<T, M>> {
        OrganizationList::by(self.client)
    }

    /// Lists the organizations with their fields: `organization_list` with `all_fields`. `pages()` returns all of them.
    pub fn list_all_fields(&self) -> OrganizationListAllFieldsBuilder<&'c Client<T, M>> {
        OrganizationListAllFields::by(self.client)
    }

    /// Shows an organization: `organization_show`.
    pub fn show(&self, organization: impl Into<OrganizationRef>) -> OrganizationShowBuilder<&'c Client<T, M>> {
        OrganizationShow::by(self.client, organization)
    }

    /// Suggests organizations that match what a user has typed: `organization_autocomplete`.
    pub fn autocomplete(&self, typed: impl Into<String>) -> OrganizationAutocompleteBuilder<&'c Client<T, M>> {
        OrganizationAutocomplete::by(self.client, typed)
    }

    /// Creates an organization: `organization_create`.
    pub fn create<'a>(&self, draft: &'a OrganizationDraft) -> OrganizationCreateBuilder<'a, &'c Client<T, M>> {
        OrganizationCreate::by(self.client, draft)
    }

    /// Overwrites an organization: `organization_update`.
    ///
    /// The call needs `users(..)`, which says what happens to the users. The organization loses any parents and extra
    /// fields that aren't in the draft. The exception is a draft with no extra fields at all: before CKAN 2.12, it
    /// leaves the organization's extra fields as they are. If you want to keep what you don't name, use
    /// [`patch`](Self::patch).
    pub fn update<'a>(&self, organization: impl Into<OrganizationRef>, draft: &'a OrganizationDraft) -> OrganizationUpdateBuilder<'a, &'c Client<T, M>> {
        OrganizationUpdate::by(self.client, organization, draft)
    }

    /// Changes individual fields of an organization: `organization_patch`.
    pub fn patch<'a>(&self, organization: impl Into<OrganizationRef>, changes: &'a OrganizationChanges) -> OrganizationPatchBuilder<'a, &'c Client<T, M>> {
        OrganizationPatch::by(self.client, organization, changes)
    }

    /// Deletes an organization, though a sysadmin can bring it back: `organization_delete`.
    ///
    /// Give it the id or name of a group and CKAN deletes that.
    pub fn delete(&self, organization: impl Into<OrganizationRef>) -> OrganizationDeleteBuilder<&'c Client<T, M>> {
        OrganizationDelete::by(self.client, organization)
    }

    /// Removes an organization for good: `organization_purge`. Sysadmins only.
    ///
    /// Give it the id or name of a group and CKAN purges that.
    pub fn purge(&self, organization: impl Into<OrganizationRef>) -> OrganizationPurgeBuilder<&'c Client<T, M>> {
        OrganizationPurge::by(self.client, organization)
    }

    /// Gives a user a role in an organization: `organization_member_create`.
    pub fn member_create(&self, organization: impl Into<OrganizationRef>, user: impl Into<UserRef>) -> OrganizationMemberCreateBuilder<&'c Client<T, M>> {
        OrganizationMemberCreate::by(self.client, organization, user)
    }

    /// Takes away a user's role in an organization: `organization_member_delete`.
    pub fn member_delete(&self, organization: impl Into<OrganizationRef>, user: impl Into<UserRef>) -> OrganizationMemberDeleteBuilder<&'c Client<T, M>> {
        OrganizationMemberDelete::by(self.client, organization, user)
    }

    /// Lists the organizations where a user has a permission: `organization_list_for_user`.
    pub fn list_for_user(&self) -> OrganizationListForUserBuilder<&'c Client<T, M>> {
        OrganizationListForUser::by(self.client)
    }
}
