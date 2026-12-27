//! Calls for following things, and for seeing who follows what.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        AmFollowingDataset,
        AmFollowingGroup,
        AmFollowingUser,
        DatasetFolloweeCount,
        DatasetFolloweeList,
        DatasetFollowerCount,
        DatasetFollowerList,
        FollowDataset,
        FollowGroup,
        FollowUser,
        FolloweeCount,
        FolloweeList,
        GroupFolloweeCount,
        GroupFolloweeList,
        GroupFollowerCount,
        GroupFollowerList,
        OrganizationFolloweeCount,
        OrganizationFolloweeList,
        OrganizationFollowerCount,
        OrganizationFollowerList,
        UnfollowDataset,
        UnfollowGroup,
        UnfollowUser,
        UserFolloweeCount,
        UserFolloweeList,
        UserFollowerCount,
        UserFollowerList,
        builders::{
            AmFollowingDatasetBuilder,
            AmFollowingGroupBuilder,
            AmFollowingUserBuilder,
            DatasetFolloweeCountBuilder,
            DatasetFolloweeListBuilder,
            DatasetFollowerCountBuilder,
            DatasetFollowerListBuilder,
            FollowDatasetBuilder,
            FollowGroupBuilder,
            FollowUserBuilder,
            FolloweeCountBuilder,
            FolloweeListBuilder,
            GroupFolloweeCountBuilder,
            GroupFolloweeListBuilder,
            GroupFollowerCountBuilder,
            GroupFollowerListBuilder,
            OrganizationFolloweeCountBuilder,
            OrganizationFolloweeListBuilder,
            OrganizationFollowerCountBuilder,
            OrganizationFollowerListBuilder,
            UnfollowDatasetBuilder,
            UnfollowGroupBuilder,
            UnfollowUserBuilder,
            UserFolloweeCountBuilder,
            UserFolloweeListBuilder,
            UserFollowerCountBuilder,
            UserFollowerListBuilder,
        },
    },
    model::{AnyGroupRef, DatasetRef, GroupRef, OrganizationRef, UserRef},
};

/// Calls for following things, and for seeing who follows what, from [`Client::follows`].
///
/// Each one is a builder that ends with `send()`.
///
/// Users can follow datasets, groups, organizations and other users. CKAN treats an organization as a group when you
/// follow it, so there's no `follow_organization`.
///
/// Three of the counts are wrong on every release, and their own docs say so.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, Transport};
///
/// async fn watch<T: Transport>(client: &Client<T>) -> Result<()> {
///     let follows = client.follows();
///     if !follows
///         .am_following_dataset("air-quality-2025")
///         .send()
///         .await?
///     {
///         follows.follow_dataset("air-quality-2025").send().await?;
///     }
///     for followee in follows.followee_list("ada").send().await? {
///         println!("{}", followee.display_name.unwrap_or_default());
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Follows<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Follows<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Follows<'c, T, M> {
        Follows { client }
    }

    /// Follows a dataset: `follow_dataset`. CKAN 2.10 refuses if you already follow it.
    pub fn follow_dataset(&self, dataset: impl Into<DatasetRef>) -> FollowDatasetBuilder<&'c Client<T, M>> {
        FollowDataset::by(self.client, dataset)
    }

    /// Stops following a dataset: `unfollow_dataset`. CKAN 2.10 refuses if you don't follow it.
    pub fn unfollow_dataset(&self, dataset: impl Into<DatasetRef>) -> UnfollowDatasetBuilder<&'c Client<T, M>> {
        UnfollowDataset::by(self.client, dataset)
    }

    /// Tells you whether you follow a dataset: `am_following_dataset`.
    pub fn am_following_dataset(&self, dataset: impl Into<DatasetRef>) -> AmFollowingDatasetBuilder<&'c Client<T, M>> {
        AmFollowingDataset::by(self.client, dataset)
    }

    /// Follows a group or an organization: `follow_group`. CKAN 2.10 refuses if you already follow it.
    pub fn follow_group(&self, group: impl Into<AnyGroupRef>) -> FollowGroupBuilder<&'c Client<T, M>> {
        FollowGroup::by(self.client, group)
    }

    /// Stops following a group or an organization: `unfollow_group`. CKAN 2.10 refuses if you don't follow it.
    pub fn unfollow_group(&self, group: impl Into<AnyGroupRef>) -> UnfollowGroupBuilder<&'c Client<T, M>> {
        UnfollowGroup::by(self.client, group)
    }

    /// Tells you whether you follow a group or an organization: `am_following_group`.
    pub fn am_following_group(&self, group: impl Into<AnyGroupRef>) -> AmFollowingGroupBuilder<&'c Client<T, M>> {
        AmFollowingGroup::by(self.client, group)
    }

    /// Follows a user: `follow_user`. CKAN 2.10 refuses if you already follow them.
    pub fn follow_user(&self, user: impl Into<UserRef>) -> FollowUserBuilder<&'c Client<T, M>> {
        FollowUser::by(self.client, user)
    }

    /// Stops following a user: `unfollow_user`. CKAN 2.10 refuses if you don't follow them.
    pub fn unfollow_user(&self, user: impl Into<UserRef>) -> UnfollowUserBuilder<&'c Client<T, M>> {
        UnfollowUser::by(self.client, user)
    }

    /// Tells you whether you follow a user: `am_following_user`.
    pub fn am_following_user(&self, user: impl Into<UserRef>) -> AmFollowingUserBuilder<&'c Client<T, M>> {
        AmFollowingUser::by(self.client, user)
    }

    /// Counts a dataset's followers: `dataset_follower_count`.
    pub fn dataset_follower_count(&self, dataset: impl Into<DatasetRef>) -> DatasetFollowerCountBuilder<&'c Client<T, M>> {
        DatasetFollowerCount::by(self.client, dataset)
    }

    /// Lists a dataset's followers: `dataset_follower_list`. Sysadmins only.
    pub fn dataset_follower_list(&self, dataset: impl Into<DatasetRef>) -> DatasetFollowerListBuilder<&'c Client<T, M>> {
        DatasetFollowerList::by(self.client, dataset)
    }

    /// Counts a group's followers: `group_follower_count`.
    pub fn group_follower_count(&self, group: impl Into<GroupRef>) -> GroupFollowerCountBuilder<&'c Client<T, M>> {
        GroupFollowerCount::by(self.client, group)
    }

    /// Lists a group's followers: `group_follower_list`. Sysadmins only.
    pub fn group_follower_list(&self, group: impl Into<GroupRef>) -> GroupFollowerListBuilder<&'c Client<T, M>> {
        GroupFollowerList::by(self.client, group)
    }

    /// Counts an organization's followers: `organization_follower_count`.
    pub fn organization_follower_count(&self, organization: impl Into<OrganizationRef>) -> OrganizationFollowerCountBuilder<&'c Client<T, M>> {
        OrganizationFollowerCount::by(self.client, organization)
    }

    /// Lists an organization's followers: `organization_follower_list`. Sysadmins only.
    pub fn organization_follower_list(&self, organization: impl Into<OrganizationRef>) -> OrganizationFollowerListBuilder<&'c Client<T, M>> {
        OrganizationFollowerList::by(self.client, organization)
    }

    /// Counts a user's followers: `user_follower_count`.
    pub fn user_follower_count(&self, user: impl Into<UserRef>) -> UserFollowerCountBuilder<&'c Client<T, M>> {
        UserFollowerCount::by(self.client, user)
    }

    /// Lists a user's followers: `user_follower_list`. Sysadmins only.
    pub fn user_follower_list(&self, user: impl Into<UserRef>) -> UserFollowerListBuilder<&'c Client<T, M>> {
        UserFollowerList::by(self.client, user)
    }

    /// Counts the datasets a user follows: `dataset_followee_count`.
    ///
    /// On every release, CKAN returns the number of groups instead. For the right number, count the items in
    /// [`dataset_followee_list`](Self::dataset_followee_list).
    pub fn dataset_followee_count(&self, user: impl Into<UserRef>) -> DatasetFolloweeCountBuilder<&'c Client<T, M>> {
        DatasetFolloweeCount::by(self.client, user)
    }

    /// Lists the datasets a user follows: `dataset_followee_list`.
    pub fn dataset_followee_list(&self, user: impl Into<UserRef>) -> DatasetFolloweeListBuilder<&'c Client<T, M>> {
        DatasetFolloweeList::by(self.client, user)
    }

    /// Counts the groups a user follows: `group_followee_count`.
    pub fn group_followee_count(&self, user: impl Into<UserRef>) -> GroupFolloweeCountBuilder<&'c Client<T, M>> {
        GroupFolloweeCount::by(self.client, user)
    }

    /// Lists the groups a user follows: `group_followee_list`.
    pub fn group_followee_list(&self, user: impl Into<UserRef>) -> GroupFolloweeListBuilder<&'c Client<T, M>> {
        GroupFolloweeList::by(self.client, user)
    }

    /// Counts the organizations a user follows: `organization_followee_count`.
    pub fn organization_followee_count(&self, user: impl Into<UserRef>) -> OrganizationFolloweeCountBuilder<&'c Client<T, M>> {
        OrganizationFolloweeCount::by(self.client, user)
    }

    /// Lists the organizations a user follows: `organization_followee_list`.
    pub fn organization_followee_list(&self, user: impl Into<UserRef>) -> OrganizationFolloweeListBuilder<&'c Client<T, M>> {
        OrganizationFolloweeList::by(self.client, user)
    }

    /// Counts the other users a user follows: `user_followee_count`.
    ///
    /// On every release, CKAN returns the number of groups instead. For the right number, count the items in
    /// [`user_followee_list`](Self::user_followee_list).
    pub fn user_followee_count(&self, user: impl Into<UserRef>) -> UserFolloweeCountBuilder<&'c Client<T, M>> {
        UserFolloweeCount::by(self.client, user)
    }

    /// Lists the other users a user follows: `user_followee_list`.
    pub fn user_followee_list(&self, user: impl Into<UserRef>) -> UserFolloweeListBuilder<&'c Client<T, M>> {
        UserFolloweeList::by(self.client, user)
    }

    /// Counts everything a user follows: `followee_count`.
    ///
    /// On every release, CKAN works this number out from the groups alone. For the right number, count the items in
    /// [`followee_list`](Self::followee_list).
    pub fn followee_count(&self, user: impl Into<UserRef>) -> FolloweeCountBuilder<&'c Client<T, M>> {
        FolloweeCount::by(self.client, user)
    }

    /// Lists everything a user follows: `followee_list`.
    pub fn followee_list(&self, user: impl Into<UserRef>) -> FolloweeListBuilder<&'c Client<T, M>> {
        FolloweeList::by(self.client, user)
    }
}
