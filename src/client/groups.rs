//! Calls for working with groups.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        GroupAutocomplete,
        GroupCreate,
        GroupDelete,
        GroupList,
        GroupListAllFields,
        GroupListAuthz,
        GroupMemberCreate,
        GroupMemberDelete,
        GroupPackageShow,
        GroupPatch,
        GroupPurge,
        GroupShow,
        GroupUpdate,
        builders::{
            GroupAutocompleteBuilder,
            GroupCreateBuilder,
            GroupDeleteBuilder,
            GroupListAllFieldsBuilder,
            GroupListAuthzBuilder,
            GroupListBuilder,
            GroupMemberCreateBuilder,
            GroupMemberDeleteBuilder,
            GroupPackageShowBuilder,
            GroupPatchBuilder,
            GroupPurgeBuilder,
            GroupShowBuilder,
            GroupUpdateBuilder,
        },
    },
    model::{GroupChanges, GroupDraft, GroupRef, UserRef},
};

/// Calls for working with groups, from [`Client::groups`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     model::{Capacity, GroupChanges, GroupDraft},
/// };
///
/// async fn found<T: Transport>(client: &Client<T>) -> Result<()> {
///     let groups = client.groups();
///     let draft = GroupDraft::builder().name("water").title("Water").build()?;
///     let created = groups.create(&draft).send().await?;
///     groups
///         .member_create(&created.id, "ada")
///         .role(Capacity::Editor)
///         .send()
///         .await?;
///
///     let changes = GroupChanges::builder()
///         .description("Rivers and lakes.")
///         .build()?;
///     groups.patch(created.id, &changes).send().await?;
///
///     for name in groups.list().pages().try_collect().await? {
///         println!("{name}");
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Groups<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Groups<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Groups<'c, T, M> {
        Groups { client }
    }

    /// Lists the groups' names: `group_list`. `pages()` returns all of them.
    pub fn list(&self) -> GroupListBuilder<&'c Client<T, M>> {
        GroupList::by(self.client)
    }

    /// Lists the groups with their fields: `group_list` with `all_fields`. `pages()` returns all of them.
    pub fn list_all_fields(&self) -> GroupListAllFieldsBuilder<&'c Client<T, M>> {
        GroupListAllFields::by(self.client)
    }

    /// Shows a group: `group_show`.
    pub fn show(&self, group: impl Into<GroupRef>) -> GroupShowBuilder<&'c Client<T, M>> {
        GroupShow::by(self.client, group)
    }

    /// Suggests groups that match what a user has typed: `group_autocomplete`.
    pub fn autocomplete(&self, typed: impl Into<String>) -> GroupAutocompleteBuilder<&'c Client<T, M>> {
        GroupAutocomplete::by(self.client, typed)
    }

    /// Creates a group: `group_create`.
    pub fn create<'a>(&self, draft: &'a GroupDraft) -> GroupCreateBuilder<'a, &'c Client<T, M>> {
        GroupCreate::by(self.client, draft)
    }

    /// Overwrites a group: `group_update`.
    ///
    /// The call needs `users(..)`, which says what happens to the users. The group loses any parents and extra fields
    /// that aren't in the draft. The exception is a draft with no extra fields at all: before CKAN 2.12, it leaves the
    /// group's extra fields as they are. If you want to keep what you don't name, use [`patch`](Self::patch).
    pub fn update<'a>(&self, group: impl Into<GroupRef>, draft: &'a GroupDraft) -> GroupUpdateBuilder<'a, &'c Client<T, M>> {
        GroupUpdate::by(self.client, group, draft)
    }

    /// Changes individual fields of a group: `group_patch`.
    pub fn patch<'a>(&self, group: impl Into<GroupRef>, changes: &'a GroupChanges) -> GroupPatchBuilder<'a, &'c Client<T, M>> {
        GroupPatch::by(self.client, group, changes)
    }

    /// Deletes a group, though a sysadmin can bring it back: `group_delete`.
    ///
    /// Give it the id or name of an organization and CKAN deletes that, even if it still has datasets.
    pub fn delete(&self, group: impl Into<GroupRef>) -> GroupDeleteBuilder<&'c Client<T, M>> {
        GroupDelete::by(self.client, group)
    }

    /// Removes a group for good: `group_purge`. Sysadmins only.
    ///
    /// Give it the id or name of an organization and CKAN purges that, even if it still has datasets.
    pub fn purge(&self, group: impl Into<GroupRef>) -> GroupPurgeBuilder<&'c Client<T, M>> {
        GroupPurge::by(self.client, group)
    }

    /// Gives a user a role in a group: `group_member_create`.
    pub fn member_create(&self, group: impl Into<GroupRef>, user: impl Into<UserRef>) -> GroupMemberCreateBuilder<&'c Client<T, M>> {
        GroupMemberCreate::by(self.client, group, user)
    }

    /// Takes away a user's role in a group: `group_member_delete`.
    pub fn member_delete(&self, group: impl Into<GroupRef>, user: impl Into<UserRef>) -> GroupMemberDeleteBuilder<&'c Client<T, M>> {
        GroupMemberDelete::by(self.client, group, user)
    }

    /// Lists the groups you may add datasets to: `group_list_authz`.
    pub fn list_authz(&self) -> GroupListAuthzBuilder<&'c Client<T, M>> {
        GroupListAuthz::by(self.client)
    }

    /// Lists a group's datasets: `group_package_show`.
    pub fn package_show(&self, group: impl Into<GroupRef>) -> GroupPackageShowBuilder<&'c Client<T, M>> {
        GroupPackageShow::by(self.client, group)
    }
}
