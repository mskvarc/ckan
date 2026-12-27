//! A site's activity streams.

use crate::model::{ActivityType, OtherFields, PermissionLabel, RawJson, RecordId};
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

/// Something a user did on a site, such as changing a dataset.
///
/// Only the id and the data are always there, because the database accepts a row without any of the others.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Activity {
    /// The id.
    pub id: RecordId,
    /// When it happened, in UTC.
    pub timestamp: Option<DateTime>,
    /// The user.
    pub user_id: Option<RecordId>,
    /// The record it was done to.
    pub object_id: Option<RecordId>,
    /// What was done.
    pub activity_type: Option<ActivityType>,
    /// What CKAN keeps with the activity, as an object. For a dataset, a group or an organization, it has the whole
    /// record as it was afterwards, under the name of its kind, and the user's name as `actor`.
    pub data: RawJson,
    /// Who can find the activity in a list, besides sysadmins: anyone who has one of these labels. If an activity about
    /// a dataset or a view has no labels, nobody else finds it. Activities about other records don't need any. CKAN
    /// 2.10 has no labels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_labels: Option<Vec<PermissionLabel>>,
    /// Whether it happened after you last looked at the dashboard. Only `dashboard_activity_list` tells you this, and
    /// what you did yourself never counts as new.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_new: Option<bool>,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// The differences between two versions of a record: before an activity and after it.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecordDiff {
    /// The differences between the record before and after, both written as indented JSON, in the format the call asked
    /// for.
    pub diff: String,
    /// The activity before, and the one the call named.
    pub activities: Vec<Activity>,
}

/// How many activities a site keeps, by age.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ActivityCounts {
    /// Those older than one day.
    pub older_than_1_day: u64,
    /// Those older than 30 days.
    pub older_than_30_days: u64,
    /// Those older than 365 days.
    pub older_than_365_days: u64,
    /// All of them.
    pub total: u64,
    /// Numbers that a plugin added.
    #[serde(flatten)]
    pub other: OtherFields,
}
