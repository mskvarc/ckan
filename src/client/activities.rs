//! Calls for reading and managing activity streams.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        ActivityCreate,
        ActivityDataShow,
        ActivityDelete,
        ActivityDeleteAll,
        ActivityDeleteAllButLatest,
        ActivityDeleteBetween,
        ActivityDeleteCounts,
        ActivityDeleteOlderThan,
        ActivityDiff,
        ActivityShow,
        DashboardActivityList,
        DashboardMarkActivitiesOld,
        DashboardNewActivitiesCount,
        GroupActivityList,
        OrganizationActivityList,
        PackageActivityList,
        RecentlyChangedPackagesActivityList,
        SendEmailNotifications,
        UserActivityList,
        builders::{
            ActivityCreateBuilder,
            ActivityDataShowBuilder,
            ActivityDeleteAllBuilder,
            ActivityDeleteAllButLatestBuilder,
            ActivityDeleteBetweenBuilder,
            ActivityDeleteBuilder,
            ActivityDeleteCountsBuilder,
            ActivityDeleteOlderThanBuilder,
            ActivityDiffBuilder,
            ActivityShowBuilder,
            DashboardActivityListBuilder,
            DashboardMarkActivitiesOldBuilder,
            DashboardNewActivitiesCountBuilder,
            GroupActivityListBuilder,
            OrganizationActivityListBuilder,
            PackageActivityListBuilder,
            RecentlyChangedPackagesActivityListBuilder,
            SendEmailNotificationsBuilder,
            UserActivityListBuilder,
        },
    },
    model::{ActivityObjectType, DatasetRef, GroupRef, OrganizationRef, RecordId, UserRef},
};
use jiff::civil::DateTime;
use std::num::NonZeroU32;

/// Calls for reading and managing activity streams, from [`Client::activities`]. They need the `activity` plugin.
///
/// Each one is a builder that ends with `send()`, and the lists also have `pages()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, Transport};
///
/// async fn print<T: Transport>(client: &Client<T>) -> Result<()> {
///     let activities = client.activities();
///     for activity in activities
///         .package_list("air-quality-2025")
///         .limit(10)
///         .send()
///         .await?
///     {
///         if let (Some(time), Some(kind)) = (activity.timestamp, activity.activity_type) {
///             println!("{time}: {kind}");
///         }
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Activities<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Activities<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Activities<'c, T, M> {
        Activities { client }
    }

    /// Lists what happened to a dataset: `package_activity_list`.
    pub fn package_list(&self, dataset: impl Into<DatasetRef>) -> PackageActivityListBuilder<&'c Client<T, M>> {
        PackageActivityList::by(self.client, dataset)
    }

    /// Lists what a user did, and what others did to them: `user_activity_list`.
    pub fn user_list(&self, user: impl Into<UserRef>) -> UserActivityListBuilder<&'c Client<T, M>> {
        UserActivityList::by(self.client, user)
    }

    /// Lists what happened to a group and its datasets: `group_activity_list`.
    pub fn group_list(&self, group: impl Into<GroupRef>) -> GroupActivityListBuilder<&'c Client<T, M>> {
        GroupActivityList::by(self.client, group)
    }

    /// Lists what happened to an organization and its datasets: `organization_activity_list`.
    pub fn organization_list(&self, organization: impl Into<OrganizationRef>) -> OrganizationActivityListBuilder<&'c Client<T, M>> {
        OrganizationActivityList::by(self.client, organization)
    }

    /// Lists what happened to all the datasets you may see: `recently_changed_packages_activity_list`.
    pub fn recently_changed_packages_list(&self) -> RecentlyChangedPackagesActivityListBuilder<&'c Client<T, M>> {
        RecentlyChangedPackagesActivityList::by(self.client)
    }

    /// Lists what happened to everything you follow: `dashboard_activity_list`.
    pub fn dashboard_list(&self) -> DashboardActivityListBuilder<&'c Client<T, M>> {
        DashboardActivityList::by(self.client)
    }

    /// Counts what you haven't seen yet: `dashboard_new_activities_count`.
    ///
    /// CKAN only counts within the latest 31 activities, or as many as `limit` says.
    pub fn dashboard_new_count(&self) -> DashboardNewActivitiesCountBuilder<&'c Client<T, M>> {
        DashboardNewActivitiesCount::by(self.client)
    }

    /// Marks everything in your dashboard as seen: `dashboard_mark_activities_old`.
    pub fn dashboard_mark_old(&self) -> DashboardMarkActivitiesOldBuilder<&'c Client<T, M>> {
        DashboardMarkActivitiesOld::by(self.client)
    }

    /// Shows an activity: `activity_show`.
    pub fn show(&self, activity: impl Into<RecordId>) -> ActivityShowBuilder<&'c Client<T, M>> {
        ActivityShow::by(self.client, activity)
    }

    /// Shows a record as it was after an activity: `activity_data_show`.
    pub fn data_show(&self, activity: impl Into<RecordId>) -> ActivityDataShowBuilder<&'c Client<T, M>> {
        ActivityDataShow::by(self.client, activity)
    }

    /// Shows what an activity changed: `activity_diff`.
    pub fn diff(&self, activity: impl Into<RecordId>, object_type: impl Into<ActivityObjectType>) -> ActivityDiffBuilder<&'c Client<T, M>> {
        ActivityDiff::by(self.client, activity, object_type)
    }

    /// Creates an activity: `activity_create`. Sysadmins only.
    pub fn create(&self) -> ActivityCreateBuilder<&'c Client<T, M>> {
        ActivityCreate::by(self.client)
    }

    /// Sends the e-mails about what's new: `send_email_notifications`. Sysadmins only.
    pub fn send_email_notifications(&self) -> SendEmailNotificationsBuilder<&'c Client<T, M>> {
        SendEmailNotifications::by(self.client)
    }

    /// Deletes one activity: `activity_delete`. Needs CKAN 2.12 and a sysadmin.
    pub fn delete(&self, activity: impl Into<RecordId>) -> ActivityDeleteBuilder<&'c Client<T, M>> {
        ActivityDelete::by(self.client, activity)
    }

    /// Deletes every activity on the site between two times in UTC: `activity_delete` with a range. Needs CKAN 2.12 and
    /// a sysadmin.
    pub fn delete_between(&self, start: impl Into<DateTime>, end: impl Into<DateTime>) -> ActivityDeleteBetweenBuilder<&'c Client<T, M>> {
        ActivityDeleteBetween::by(self.client, start, end)
    }

    /// Deletes every activity on the site that's older than a number of days: `activity_delete` with `offset_days`.
    /// Needs CKAN 2.12 and a sysadmin.
    pub fn delete_older_than(&self, days: impl Into<NonZeroU32>) -> ActivityDeleteOlderThanBuilder<&'c Client<T, M>> {
        ActivityDeleteOlderThan::by(self.client, days)
    }

    /// Deletes every activity on the site except the latest ones about each record: `activity_delete` with `keep`.
    /// Needs CKAN 2.12 and a sysadmin.
    pub fn delete_all_but_latest(&self, keep: impl Into<NonZeroU32>) -> ActivityDeleteAllButLatestBuilder<&'c Client<T, M>> {
        ActivityDeleteAllButLatest::by(self.client, keep)
    }

    /// Deletes **every activity** on the site: `activity_delete_all`. Needs CKAN 2.12 and a sysadmin.
    pub fn delete_all(&self) -> ActivityDeleteAllBuilder<&'c Client<T, M>> {
        ActivityDeleteAll::by(self.client)
    }

    /// Counts the site's activities by age, without deleting any: `activity_delete_counts`. Needs CKAN 2.12 and a
    /// sysadmin.
    pub fn delete_counts(&self) -> ActivityDeleteCountsBuilder<&'c Client<T, M>> {
        ActivityDeleteCounts::by(self.client)
    }
}
