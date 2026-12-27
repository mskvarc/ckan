//! Operations on activity streams.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::CkanVersion,
};

#[macro_use]
mod list;

pub(super) mod activity_create;
pub(super) mod activity_data_show;
pub(super) mod activity_delete;
pub(super) mod activity_delete_all;
pub(super) mod activity_delete_all_but_latest;
pub(super) mod activity_delete_between;
pub(super) mod activity_delete_counts;
pub(super) mod activity_delete_older_than;
pub(super) mod activity_diff;
pub(super) mod activity_show;
pub(super) mod dashboard_activity_list;
pub(super) mod dashboard_mark_activities_old;
pub(super) mod dashboard_new_activities_count;
pub(super) mod group_activity_list;
pub(super) mod organization_activity_list;
pub(super) mod package_activity_list;
pub(super) mod recently_changed_packages_activity_list;
pub(super) mod send_email_notifications;
pub(super) mod user_activity_list;

/// What every action on activities needs: the `activity` plugin. A site without it refuses the call as an action it
/// doesn't know.
fn activity() -> Requirement {
    Requirement::plugin("activity", SiteReaction::Refuses)
}

/// What the actions that delete activities need: CKAN 2.12 and the plugin.
fn deletion() -> Requirement {
    activity().and(Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Refuses))
}
