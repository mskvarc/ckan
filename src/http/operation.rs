//! The operations: one type for each action, and what you need to write your own.
//!
//! An operation is a value that says which action to call, with what, and how to read the answer. It doesn't send
//! anything itself: [`ApiEndpoint::request`](crate::http::ApiEndpoint::request) turns it into an HTTP request and
//! [`decode`](crate::http::decode) reads the response, or a [`Client`](crate::client::Client) does both.
//!
//! Each one is named after its action. If an action does two different things depending on its arguments, it's two
//! operations here, so what a call returns or removes doesn't depend on an argument.
//!
//! # Writing an operation
//!
//! [`Operation`], [`Paged`], [`SeenItems`], [`ActionName`], [`Arguments`], [`ArgumentsError`].
//!
//! # What a call needs from a site
//!
//! [`Requirement`], [`SiteReaction`], [`CallPart`], [`ArgumentName`].
//!
//! # Who sends a call
//!
//! [`Caller`], [`StreamingCaller`].
//!
//! # Datasets
//!
//! Reading:
//! [`PackageSearch`], [`PackageShow`], [`PackageList`], [`PackageAutocomplete`], [`CurrentPackageListWithResources`].
//!
//! Writing:
//! [`PackageCreate`], [`PackageUpdate`], [`PackagePatch`], [`PackageRevise`], [`PackageDelete`], [`DatasetPurge`],
//! [`PackageResourceReorder`], [`PackageOwnerOrgUpdate`], [`BulkUpdatePrivate`], [`BulkUpdatePublic`],
//! [`BulkUpdateDelete`].
//!
//! # Relationships
//!
//! [`PackageRelationshipCreate`], [`PackageRelationshipDelete`], [`PackageRelationshipUpdate`],
//! [`PackageRelationshipsList`].
//!
//! # Resources
//!
//! [`FormatAutocomplete`], [`ResourceCreate`], [`ResourceDelete`], [`ResourcePatch`], [`ResourceSearch`],
//! [`ResourceShow`], [`ResourceUpdate`].
//!
//! # Resource views
//!
//! [`PackageCreateDefaultResourceViews`], [`ResourceCreateDefaultResourceViews`], [`ResourceViewClear`],
//! [`ResourceViewClearAll`], [`ResourceViewCreate`], [`ResourceViewDelete`], [`ResourceViewList`],
//! [`ResourceViewReorder`], [`ResourceViewShow`], [`ResourceViewUpdate`].
//!
//! # Groups
//!
//! [`GroupAutocomplete`], [`GroupCreate`], [`GroupDelete`], [`GroupList`], [`GroupListAllFields`], [`GroupListAuthz`],
//! [`GroupMemberCreate`], [`GroupMemberDelete`], [`GroupPackageShow`], [`GroupPatch`], [`GroupPurge`], [`GroupShow`],
//! [`GroupUpdate`].
//!
//! # Organizations
//!
//! [`OrganizationAutocomplete`], [`OrganizationCreate`], [`OrganizationDelete`], [`OrganizationList`],
//! [`OrganizationListAllFields`], [`OrganizationListForUser`], [`OrganizationMemberCreate`],
//! [`OrganizationMemberDelete`], [`OrganizationPatch`], [`OrganizationPurge`], [`OrganizationShow`],
//! [`OrganizationUpdate`].
//!
//! # Members of groups
//!
//! [`MemberCreate`], [`MemberDelete`], [`MemberList`], [`MemberRolesList`].
//!
//! # Users
//!
//! [`UserAutocomplete`], [`UserCreate`], [`UserDelete`], [`UserInvite`], [`UserList`], [`UserListNames`],
//! [`UserPatch`], [`UserShow`], [`UserShowSelf`], [`UserUpdate`].
//!
//! # Collaborators of datasets
//!
//! [`PackageCollaboratorCreate`], [`PackageCollaboratorDelete`], [`PackageCollaboratorList`],
//! [`PackageCollaboratorListForUser`].
//!
//! # API tokens
//!
//! [`ApiTokenCreate`], [`ApiTokenList`], [`ApiTokenRevoke`].
//!
//! # Following
//!
//! [`AmFollowingDataset`], [`AmFollowingGroup`], [`AmFollowingUser`], [`DatasetFolloweeCount`],
//! [`DatasetFolloweeList`], [`DatasetFollowerCount`], [`DatasetFollowerList`], [`FollowDataset`], [`FollowGroup`],
//! [`FollowUser`], [`FolloweeCount`], [`FolloweeList`], [`GroupFolloweeCount`], [`GroupFolloweeList`],
//! [`GroupFollowerCount`], [`GroupFollowerList`], [`OrganizationFolloweeCount`], [`OrganizationFolloweeList`],
//! [`OrganizationFollowerCount`], [`OrganizationFollowerList`], [`UnfollowDataset`], [`UnfollowGroup`],
//! [`UnfollowUser`], [`UserFolloweeCount`], [`UserFolloweeList`], [`UserFollowerCount`], [`UserFollowerList`].
//!
//! # Tags
//!
//! [`TagAutocomplete`], [`TagCreate`], [`TagDelete`], [`TagList`], [`TagListAllFields`], [`TagSearch`], [`TagShow`].
//!
//! # Vocabularies of tags
//!
//! [`VocabularyCreate`], [`VocabularyDelete`], [`VocabularyList`], [`VocabularyShow`], [`VocabularyUpdate`].
//!
//! # Translations of terms
//!
//! [`TermTranslationShow`], [`TermTranslationShowAll`], [`TermTranslationUpdate`], [`TermTranslationUpdateMany`].
//!
//! # Files
//!
//! [`FileCreate`], [`FileDelete`], [`FileOwnerScan`], [`FileOwnerScanSelf`], [`FileOwnershipTransfer`], [`FilePin`],
//! [`FileRegister`], [`FileRename`], [`FileShow`], [`FileUnpin`].
//!
//! # Tables of the `DataStore`
//!
//! [`DatastoreCreate`], [`DatastoreCreateWithResource`], [`DatastoreDelete`], [`DatastoreDropTable`],
//! [`DatastoreFunctionCreate`], [`DatastoreFunctionDelete`], [`DatastoreInfo`], [`DatastoreRecordsDelete`],
//! [`DatastoreRecordsDeleteAll`], [`DatastoreRunTriggers`], [`DatastoreSearch`], [`DatastoreSearchCsv`],
//! [`DatastoreSearchLists`], [`DatastoreSearchSql`], [`DatastoreSearchTsv`], [`DatastoreUpsert`].
//!
//! # Loading files into tables
//!
//! [`DatapusherStatus`], [`DatapusherSubmit`].
//!
//! # Activity streams
//!
//! [`ActivityCreate`], [`ActivityDataShow`], [`ActivityDelete`], [`ActivityDeleteAll`], [`ActivityDeleteAllButLatest`],
//! [`ActivityDeleteBetween`], [`ActivityDeleteCounts`], [`ActivityDeleteOlderThan`], [`ActivityDiff`],
//! [`ActivityShow`], [`DashboardActivityList`], [`DashboardMarkActivitiesOld`], [`DashboardNewActivitiesCount`],
//! [`GroupActivityList`], [`OrganizationActivityList`], [`PackageActivityList`],
//! [`RecentlyChangedPackagesActivityList`], [`SendEmailNotifications`], [`UserActivityList`].
//!
//! # The site
//!
//! [`ConfigOptionList`], [`ConfigOptionShow`], [`ConfigOptionUpdate`], [`HelpShow`], [`LicenseList`], [`StatusShow`].
//!
//! # Background jobs
//!
//! [`JobCancel`], [`JobClear`], [`JobClearAll`], [`JobList`], [`JobListIds`], [`JobShow`].
//!
//! # Task statuses
//!
//! [`TaskStatusDelete`], [`TaskStatusShow`], [`TaskStatusShowOfEntity`], [`TaskStatusUpdate`],
//! [`TaskStatusUpdateMany`].
//!
//! # Builders
//!
//! The builders for these types are in [`builders`].

pub use crate::http::operation::{
    action_name::ActionName,
    activities::{
        activity_create::ActivityCreate,
        activity_data_show::ActivityDataShow,
        activity_delete::ActivityDelete,
        activity_delete_all::ActivityDeleteAll,
        activity_delete_all_but_latest::ActivityDeleteAllButLatest,
        activity_delete_between::ActivityDeleteBetween,
        activity_delete_counts::ActivityDeleteCounts,
        activity_delete_older_than::ActivityDeleteOlderThan,
        activity_diff::ActivityDiff,
        activity_show::ActivityShow,
        dashboard_activity_list::DashboardActivityList,
        dashboard_mark_activities_old::DashboardMarkActivitiesOld,
        dashboard_new_activities_count::DashboardNewActivitiesCount,
        group_activity_list::GroupActivityList,
        organization_activity_list::OrganizationActivityList,
        package_activity_list::PackageActivityList,
        recently_changed_packages_activity_list::RecentlyChangedPackagesActivityList,
        send_email_notifications::SendEmailNotifications,
        user_activity_list::UserActivityList,
    },
    api_tokens::{api_token_create::ApiTokenCreate, api_token_list::ApiTokenList, api_token_revoke::ApiTokenRevoke},
    argument_name::ArgumentName,
    arguments::{Arguments, ArgumentsError},
    binding::Operation,
    call_part::CallPart,
    caller::{Caller, StreamingCaller},
    collaborators::{
        package_collaborator_create::PackageCollaboratorCreate,
        package_collaborator_delete::PackageCollaboratorDelete,
        package_collaborator_list::PackageCollaboratorList,
        package_collaborator_list_for_user::PackageCollaboratorListForUser,
    },
    datapusher::{datapusher_status::DatapusherStatus, datapusher_submit::DatapusherSubmit},
    datasets::{
        bulk_update_delete::BulkUpdateDelete,
        bulk_update_private::BulkUpdatePrivate,
        bulk_update_public::BulkUpdatePublic,
        current_package_list_with_resources::CurrentPackageListWithResources,
        dataset_purge::DatasetPurge,
        package_autocomplete::PackageAutocomplete,
        package_create::PackageCreate,
        package_delete::PackageDelete,
        package_list::PackageList,
        package_owner_org_update::PackageOwnerOrgUpdate,
        package_patch::PackagePatch,
        package_resource_reorder::PackageResourceReorder,
        package_revise::PackageRevise,
        package_search::PackageSearch,
        package_show::PackageShow,
        package_update::PackageUpdate,
    },
    datastore::{
        datastore_create::DatastoreCreate,
        datastore_create_with_resource::DatastoreCreateWithResource,
        datastore_delete::DatastoreDelete,
        datastore_drop_table::DatastoreDropTable,
        datastore_function_create::DatastoreFunctionCreate,
        datastore_function_delete::DatastoreFunctionDelete,
        datastore_info::DatastoreInfo,
        datastore_records_delete::DatastoreRecordsDelete,
        datastore_records_delete_all::DatastoreRecordsDeleteAll,
        datastore_run_triggers::DatastoreRunTriggers,
        datastore_search::DatastoreSearch,
        datastore_search_csv::DatastoreSearchCsv,
        datastore_search_lists::DatastoreSearchLists,
        datastore_search_sql::DatastoreSearchSql,
        datastore_search_tsv::DatastoreSearchTsv,
        datastore_upsert::DatastoreUpsert,
    },
    files::{
        file_create::FileCreate,
        file_delete::FileDelete,
        file_owner_scan::FileOwnerScan,
        file_owner_scan_self::FileOwnerScanSelf,
        file_ownership_transfer::FileOwnershipTransfer,
        file_pin::FilePin,
        file_register::FileRegister,
        file_rename::FileRename,
        file_show::FileShow,
        file_unpin::FileUnpin,
    },
    follows::{
        am_following_dataset::AmFollowingDataset,
        am_following_group::AmFollowingGroup,
        am_following_user::AmFollowingUser,
        dataset_followee_count::DatasetFolloweeCount,
        dataset_followee_list::DatasetFolloweeList,
        dataset_follower_count::DatasetFollowerCount,
        dataset_follower_list::DatasetFollowerList,
        follow_dataset::FollowDataset,
        follow_group::FollowGroup,
        follow_user::FollowUser,
        followee_count::FolloweeCount,
        followee_list::FolloweeList,
        group_followee_count::GroupFolloweeCount,
        group_followee_list::GroupFolloweeList,
        group_follower_count::GroupFollowerCount,
        group_follower_list::GroupFollowerList,
        organization_followee_count::OrganizationFolloweeCount,
        organization_followee_list::OrganizationFolloweeList,
        organization_follower_count::OrganizationFollowerCount,
        organization_follower_list::OrganizationFollowerList,
        unfollow_dataset::UnfollowDataset,
        unfollow_group::UnfollowGroup,
        unfollow_user::UnfollowUser,
        user_followee_count::UserFolloweeCount,
        user_followee_list::UserFolloweeList,
        user_follower_count::UserFollowerCount,
        user_follower_list::UserFollowerList,
    },
    groups::{
        group_autocomplete::GroupAutocomplete,
        group_create::GroupCreate,
        group_delete::GroupDelete,
        group_list::GroupList,
        group_list_all_fields::GroupListAllFields,
        group_list_authz::GroupListAuthz,
        group_member_create::GroupMemberCreate,
        group_member_delete::GroupMemberDelete,
        group_package_show::GroupPackageShow,
        group_patch::GroupPatch,
        group_purge::GroupPurge,
        group_show::GroupShow,
        group_update::GroupUpdate,
    },
    jobs::{job_cancel::JobCancel, job_clear::JobClear, job_clear_all::JobClearAll, job_list::JobList, job_list_ids::JobListIds, job_show::JobShow},
    members::{member_create::MemberCreate, member_delete::MemberDelete, member_list::MemberList, member_roles_list::MemberRolesList},
    organizations::{
        organization_autocomplete::OrganizationAutocomplete,
        organization_create::OrganizationCreate,
        organization_delete::OrganizationDelete,
        organization_list::OrganizationList,
        organization_list_all_fields::OrganizationListAllFields,
        organization_list_for_user::OrganizationListForUser,
        organization_member_create::OrganizationMemberCreate,
        organization_member_delete::OrganizationMemberDelete,
        organization_patch::OrganizationPatch,
        organization_purge::OrganizationPurge,
        organization_show::OrganizationShow,
        organization_update::OrganizationUpdate,
    },
    paged::Paged,
    relationships::{
        package_relationship_create::PackageRelationshipCreate,
        package_relationship_delete::PackageRelationshipDelete,
        package_relationship_update::PackageRelationshipUpdate,
        package_relationships_list::PackageRelationshipsList,
    },
    requirement::Requirement,
    resource_views::{
        package_create_default_resource_views::PackageCreateDefaultResourceViews,
        resource_create_default_resource_views::ResourceCreateDefaultResourceViews,
        resource_view_clear::ResourceViewClear,
        resource_view_clear_all::ResourceViewClearAll,
        resource_view_create::ResourceViewCreate,
        resource_view_delete::ResourceViewDelete,
        resource_view_list::ResourceViewList,
        resource_view_reorder::ResourceViewReorder,
        resource_view_show::ResourceViewShow,
        resource_view_update::ResourceViewUpdate,
    },
    resources::{
        format_autocomplete::FormatAutocomplete,
        resource_create::ResourceCreate,
        resource_delete::ResourceDelete,
        resource_patch::ResourcePatch,
        resource_search::ResourceSearch,
        resource_show::ResourceShow,
        resource_update::ResourceUpdate,
    },
    seen_items::SeenItems,
    site::{
        config_option_list::ConfigOptionList,
        config_option_show::ConfigOptionShow,
        config_option_update::ConfigOptionUpdate,
        help_show::HelpShow,
        license_list::LicenseList,
        status_show::StatusShow,
    },
    site_reaction::SiteReaction,
    tags::{
        tag_autocomplete::TagAutocomplete,
        tag_create::TagCreate,
        tag_delete::TagDelete,
        tag_list::TagList,
        tag_list_all_fields::TagListAllFields,
        tag_search::TagSearch,
        tag_show::TagShow,
    },
    task_statuses::{
        task_status_delete::TaskStatusDelete,
        task_status_show::TaskStatusShow,
        task_status_show_of_entity::TaskStatusShowOfEntity,
        task_status_update::TaskStatusUpdate,
        task_status_update_many::TaskStatusUpdateMany,
    },
    translations::{
        term_translation_show::TermTranslationShow,
        term_translation_show_all::TermTranslationShowAll,
        term_translation_update::TermTranslationUpdate,
        term_translation_update_many::TermTranslationUpdateMany,
    },
    users::{
        user_autocomplete::UserAutocomplete,
        user_create::UserCreate,
        user_delete::UserDelete,
        user_invite::UserInvite,
        user_list::UserList,
        user_list_names::UserListNames,
        user_patch::UserPatch,
        user_show::UserShow,
        user_show_self::UserShowSelf,
        user_update::UserUpdate,
    },
    vocabularies::{
        vocabulary_create::VocabularyCreate,
        vocabulary_delete::VocabularyDelete,
        vocabulary_list::VocabularyList,
        vocabulary_show::VocabularyShow,
        vocabulary_update::VocabularyUpdate,
    },
};

#[macro_use]
mod definition;

mod action_name;
mod activities;
mod api_tokens;
mod argument_name;
mod arguments;
mod binding;
pub mod builders;
mod call_part;
mod caller;
mod collaborators;
mod datapusher;
mod datasets;
mod datastore;
mod files;
mod follows;
mod groups;
mod jobs;
mod members;
mod organizations;
mod paged;
mod relationships;
pub(crate) mod requirement;
mod resource_views;
mod resources;
mod seen_items;
mod site;
mod site_reaction;
mod streamed;
mod tags;
mod task_statuses;
mod translations;
mod users;
mod vocabularies;
