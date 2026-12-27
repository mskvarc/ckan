//! Calls for working with users.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        UserAutocomplete,
        UserCreate,
        UserDelete,
        UserInvite,
        UserList,
        UserListNames,
        UserPatch,
        UserShow,
        UserShowSelf,
        UserUpdate,
        builders::{
            UserAutocompleteBuilder,
            UserCreateBuilder,
            UserDeleteBuilder,
            UserInviteBuilder,
            UserListBuilder,
            UserListNamesBuilder,
            UserPatchBuilder,
            UserShowBuilder,
            UserShowSelfBuilder,
            UserUpdateBuilder,
        },
    },
    model::{AnyGroupRef, NewPassword, UserChanges, UserDraft, UserRef},
};

/// Calls for working with users, from [`Client::users`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     model::{Capacity, UserDraft},
/// };
///
/// async fn sign_up<T: Transport>(client: &Client<T>, password: &str) -> Result<()> {
///     let users = client.users();
///     let draft = UserDraft::builder()
///         .name("ada")
///         .email("ada@example.org")
///         .fullname("Ada Author")
///         .build()?;
///     users.create(&draft, password).send().await?;
///
///     let invited = users
///         .invite("grace@example.org", "environment-agency")
///         .role(Capacity::Editor)
///         .send()
///         .await?;
///     println!("{} was invited", invited.name);
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Users<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Users<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Users<'c, T, M> {
        Users { client }
    }

    /// Lists the users: `user_list`.
    pub fn list(&self) -> UserListBuilder<&'c Client<T, M>> {
        UserList::by(self.client)
    }

    /// Lists the users' names: `user_list` without `all_fields`.
    pub fn list_names(&self) -> UserListNamesBuilder<&'c Client<T, M>> {
        UserListNames::by(self.client)
    }

    /// Shows a user: `user_show`.
    pub fn show(&self, user: impl Into<UserRef>) -> UserShowBuilder<&'c Client<T, M>> {
        UserShow::by(self.client, user)
    }

    /// Shows the user your token belongs to: `user_show` without a user.
    pub fn show_self(&self) -> UserShowSelfBuilder<&'c Client<T, M>> {
        UserShowSelf::by(self.client)
    }

    /// Suggests users that match what someone has typed: `user_autocomplete`.
    pub fn autocomplete(&self, typed: impl Into<String>) -> UserAutocompleteBuilder<&'c Client<T, M>> {
        UserAutocomplete::by(self.client, typed)
    }

    /// Creates a user: `user_create`. Sysadmins only, unless the site is configured differently.
    pub fn create<'a>(&self, draft: &'a UserDraft, password: impl Into<NewPassword>) -> UserCreateBuilder<'a, &'c Client<T, M>> {
        UserCreate::by(self.client, draft, password)
    }

    /// Overwrites a user: `user_update`.
    ///
    /// CKAN keeps whatever the draft doesn't set. CKAN 2.10 refuses to change a user's name.
    pub fn update<'a>(&self, user: impl Into<UserRef>, draft: &'a UserDraft) -> UserUpdateBuilder<'a, &'c Client<T, M>> {
        UserUpdate::by(self.client, user, draft)
    }

    /// Changes individual fields of a user: `user_patch`.
    pub fn patch<'a>(&self, user: impl Into<UserRef>, changes: &'a UserChanges) -> UserPatchBuilder<'a, &'c Client<T, M>> {
        UserPatch::by(self.client, user, changes)
    }

    /// Creates a user with a role in a group or an organization, and sends them an invitation: `user_invite`.
    pub fn invite(&self, email: impl Into<String>, group: impl Into<AnyGroupRef>) -> UserInviteBuilder<&'c Client<T, M>> {
        UserInvite::by(self.client, email, group)
    }

    /// Deletes a user: `user_delete`. Sysadmins only.
    pub fn delete(&self, user: impl Into<UserRef>) -> UserDeleteBuilder<&'c Client<T, M>> {
        UserDelete::by(self.client, user)
    }
}
