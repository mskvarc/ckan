//! Calls for working with what belongs to groups and organizations.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        MemberCreate,
        MemberDelete,
        MemberList,
        MemberRolesList,
        builders::{MemberCreateBuilder, MemberDeleteBuilder, MemberListBuilder, MemberRolesListBuilder},
    },
    model::{AnyGroupRef, RecordRef},
};

/// Calls for working with what belongs to groups and organizations, from [`Client::members`].
///
/// Each one is a builder that ends with `send()`.
///
/// They're the same for both. For users, [`Groups`](crate::client::Groups) and
/// [`Organizations`](crate::client::Organizations) have calls that also check the role.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     model::{Capacity, MemberType},
/// };
///
/// async fn collect<T: Transport>(client: &Client<T>) -> Result<()> {
///     let members = client.members();
///     members
///         .create("water", "air-quality-2025")
///         .object_type(MemberType::Package)
///         .capacity(Capacity::Public)
///         .send()
///         .await?;
///     let datasets = members
///         .list("water")
///         .object_type(MemberType::Package)
///         .send()
///         .await?;
///     println!("{} datasets", datasets.len());
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Members<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Members<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Members<'c, T, M> {
        Members { client }
    }

    /// Lists what belongs to a group or an organization: `member_list`.
    pub fn list(&self, group: impl Into<AnyGroupRef>) -> MemberListBuilder<&'c Client<T, M>> {
        MemberList::by(self.client, group)
    }

    /// Lists the roles users can have: `member_roles_list`.
    pub fn roles_list(&self) -> MemberRolesListBuilder<&'c Client<T, M>> {
        MemberRolesList::by(self.client)
    }

    /// Adds a record to a group or an organization, or changes what it is there: `member_create`.
    pub fn create(&self, group: impl Into<AnyGroupRef>, record: impl Into<RecordRef>) -> MemberCreateBuilder<&'c Client<T, M>> {
        MemberCreate::by(self.client, group, record)
    }

    /// Takes a record out of a group or an organization: `member_delete`.
    pub fn delete(&self, group: impl Into<AnyGroupRef>, record: impl Into<RecordRef>) -> MemberDeleteBuilder<&'c Client<T, M>> {
        MemberDelete::by(self.client, group, record)
    }
}
