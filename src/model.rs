//! The documents you exchange with a site, and the values in them.
//!
//! Nothing here needs HTTP, so you get this namespace with any set of features.
//!
//! What you write and what a site returns are different types. A `Draft` is a whole record to write, and `Changes` are
//! the parts of one that a patch changes.
//!
//! # Datasets
//!
//! A site returns a [`Dataset`]. You write a [`DatasetDraft`] or [`DatasetChanges`].
//!
//! [`DatasetName`], [`DatasetType`], [`Visibility`], [`State`], [`LicenseId`], [`DatasetOrganization`],
//! [`DatasetGroup`], [`GroupType`], [`Extra`].
//!
//! Searching: [`FoundDatasets`], [`SearchFacets`], [`Facet`], [`FacetItem`], [`FacetField`], [`FacetLimit`],
//! [`DatasetSuggestion`], [`MatchedField`].
//!
//! Changing: [`Resources`], [`ReorderedResources`], [`FieldPath`], [`RevisedDataset`].
//!
//! # Relationships
//!
//! [`Relationship`], [`RelationshipType`].
//!
//! # Tags
//!
//! [`Tag`], [`TagDraft`], [`TagName`], [`FoundTags`].
//!
//! [`Vocabulary`], [`VocabularyName`].
//!
//! Translations of tags and other terms: [`TermTranslation`], [`TermTranslationDraft`].
//!
//! # Resources
//!
//! A site returns a [`Resource`]. You write a [`ResourceDraft`] or [`ResourceChanges`].
//!
//! [`ResourceFormat`], [`ResourceType`], [`UrlType`], [`MediaTypeText`], [`FileHash`], [`FoundResources`],
//! [`ResourceTerm`], [`ResourceField`].
//!
//! # Resource views
//!
//! [`ResourceView`], [`ViewType`], [`ReorderedViews`].
//!
//! # Groups and organizations
//!
//! A site returns a [`Group`] or an [`Organization`]. You write a [`GroupDraft`] or [`GroupChanges`], and an
//! [`OrganizationDraft`] or [`OrganizationChanges`].
//!
//! For groups: [`GroupName`], [`ParentGroup`], [`ParentGroupDraft`], [`GroupDataset`], [`GroupSuggestion`].
//!
//! A dataset inside either: [`GroupedDataset`].
//!
//! For organizations: [`OrganizationName`], [`ParentOrganization`], [`ParentOrganizationDraft`],
//! [`OrganizationSuggestion`].
//!
//! Sorting a list of either: [`GroupOrder`], [`GroupField`].
//!
//! Members: [`Capacity`], [`MemberDraft`], [`Members`], [`Membership`], [`MemberType`], [`MemberRow`], [`MemberRole`],
//! [`Permission`].
//!
//! # Users
//!
//! A site returns a [`User`]. You write a [`UserDraft`] or [`UserChanges`].
//!
//! [`UserName`], [`EmailHash`], [`SysadminRights`], [`ActivityEmails`], [`PluginExtras`], [`UserSuggestion`],
//! [`UserOrder`].
//!
//! Collaborators of a dataset: [`Collaborator`], [`Collaboration`].
//!
//! Following: [`Follow`], [`Followee`], [`Followed`].
//!
//! # The site
//!
//! [`SiteStatus`], [`PluginName`], [`Locale`], [`CkanVersion`], [`CkanVersionError`], [`ReportedVersion`].
//!
//! Licenses: [`License`], [`LicenseConformance`].
//!
//! Settings: [`ConfigOption`], [`ConfigValue`], [`ConfigSettings`].
//!
//! Background jobs: [`Job`], [`JobId`], [`QueueName`].
//!
//! How a task went: [`TaskStatus`], [`TaskStatusDraft`], [`UpdatedTaskStatuses`], [`EntityType`], [`TaskType`],
//! [`TaskKey`], [`TaskState`].
//!
//! # Files
//!
//! [`File`], [`FoundFiles`], [`FileOwner`], [`FileOwnerType`], [`FileOrder`], [`FileField`], [`StorageName`],
//! [`FileLocation`], [`HashAlgorithm`].
//!
//! # Tables
//!
//! What a site tells you about a table: [`TableInfo`], [`TableMeta`], [`TableType`], [`Field`], [`FieldSchema`],
//! [`DataTable`], [`TableField`].
//!
//! Creating one: [`TableResourceDraft`], [`FieldDraft`], [`FieldInfo`], [`FieldName`], [`FieldType`], [`TableAlias`],
//! [`TableIndex`], [`Trigger`].
//!
//! Records: [`Record`], [`FieldRef`], [`UpsertMethod`], [`UpsertedRecords`], [`DeletedRecords`], [`RecordCount`].
//!
//! Searching: [`TableRef`], [`TextSearch`], [`TextLanguage`], [`FoundRecords`], [`CsvRecords`], [`TsvRecords`],
//! [`NextPage`], [`SqlRecords`].
//!
//! Functions for triggers: [`FunctionName`], [`FunctionArgument`], [`FunctionArgumentName`], [`ArgumentMode`],
//! [`TypeName`].
//!
//! Loading a file into a table: [`DatapusherJob`], [`JobKey`].
//!
//! # Activities
//!
//! [`Activity`], [`ActivityType`], [`ActivityObjectType`], [`PermissionLabel`], [`RecordDiff`], [`DiffType`],
//! [`ActivityCounts`], [`ActivityTime`].
//!
//! # Any record
//!
//! Looking one up: [`RecordId`], [`DatasetRef`], [`GroupRef`], [`OrganizationRef`], [`AnyGroupRef`], [`UserRef`],
//! [`TagRef`], [`VocabularyRef`], [`RecordRef`], [`RecordKey`].
//!
//! Writing one: [`Change`], [`List`], [`Unchecked`], [`DraftError`], [`RefusedName`], [`NameError`],
//! [`IncompleteRecord`].
//!
//! Fields that plugins add: [`OtherFields`], [`FieldsError`].
//!
//! # Authentication
//!
//! [`SecretToken`], [`SecretTokenError`], [`ApiToken`], [`NewApiToken`], [`ApiTokenKey`], [`TokenLifetime`],
//! [`ApiKey`].
//!
//! [`Password`], [`PasswordHash`], [`NewPassword`].
//!
//! # JSON
//!
//! [`RawJson`], [`InvalidJson`], [`UnwritableError`], [`ShapeError`].
//!
//! # Builders
//!
//! The builders for these types are in [`builders`].

pub use crate::model::{
    account::{ActivityEmails, SysadminRights},
    activity::{Activity, ActivityCounts, RecordDiff},
    activity_time::ActivityTime,
    activity_type::{ActivityObjectType, ActivityType, DiffType, PermissionLabel},
    api_key::ApiKey,
    api_token::{ApiToken, ApiTokenKey, NewApiToken},
    capacity::Capacity,
    change::Change,
    ckan_version::{CkanVersion, CkanVersionError},
    collaborator::{Collaboration, Collaborator},
    config_option::{ConfigOption, ConfigSettings, ConfigValue},
    data_table::{DataTable, TableField},
    datapusher_job::{DatapusherJob, JobKey},
    dataset::{Dataset, GroupedDataset},
    dataset_draft::{DatasetChanges, DatasetDraft},
    dataset_group::{DatasetGroup, DatasetOrganization},
    dataset_suggestion::{DatasetSuggestion, MatchedField},
    dataset_type::DatasetType,
    delimited_records::{CsvRecords, TsvRecords},
    draft_error::{DraftError, RefusedName},
    email_hash::EmailHash,
    extra::Extra,
    facet_field::FacetField,
    facet_limit::FacetLimit,
    field::{Field, FieldInfo, FieldSchema},
    field_draft::FieldDraft,
    field_path::FieldPath,
    field_ref::FieldRef,
    field_type::FieldType,
    file::{File, FoundFiles},
    file_hash::FileHash,
    file_order::{FileField, FileOrder},
    file_owner::{FileOwner, FileOwnerType},
    follow::{Follow, Followed, Followee},
    found_datasets::{Facet, FacetItem, FoundDatasets, SearchFacets},
    found_records::FoundRecords,
    found_resources::{FoundResources, ResourceTerm},
    function::{ArgumentMode, FunctionArgument, FunctionArgumentName, FunctionName, TypeName},
    group::{Group, Organization},
    group_dataset::GroupDataset,
    group_draft::{GroupChanges, GroupDraft, OrganizationChanges, OrganizationDraft},
    group_type::GroupType,
    incomplete_record::IncompleteRecord,
    job::Job,
    job_id::JobId,
    license::{License, LicenseConformance},
    license_id::LicenseId,
    list::List,
    locale::Locale,
    media_type_text::MediaTypeText,
    members::{MemberDraft, Members},
    membership::{MemberRole, MemberRow, MemberType, Membership},
    name::{DatasetName, FieldName, GroupName, NameError, OrganizationName, TagName, UserName, VocabularyName},
    next_page::NextPage,
    other_fields::{FieldsError, OtherFields},
    parent_group::{ParentGroup, ParentGroupDraft, ParentOrganization, ParentOrganizationDraft},
    password::{NewPassword, Password, PasswordHash},
    permission::Permission,
    plugin_extras::PluginExtras,
    plugin_name::PluginName,
    queue_name::QueueName,
    raw_json::{InvalidJson, RawJson, UnwritableError},
    record::Record,
    record_count::RecordCount,
    record_id::RecordId,
    record_order::{GroupField, GroupOrder, UserOrder},
    record_ref::{AnyGroupRef, DatasetRef, GroupRef, OrganizationRef, RecordKey, RecordRef, TagRef, UserRef, VocabularyRef},
    relationship::{Relationship, RelationshipType},
    reordered::{ReorderedResources, ReorderedViews},
    reported_version::ReportedVersion,
    resource::Resource,
    resource_draft::{ResourceChanges, ResourceDraft},
    resource_field::ResourceField,
    resource_format::ResourceFormat,
    resource_type::ResourceType,
    resource_view::ResourceView,
    resources::Resources,
    revised_dataset::RevisedDataset,
    secret_token::{SecretToken, SecretTokenError},
    shape_error::ShapeError,
    site_status::SiteStatus,
    sql_records::SqlRecords,
    state::State,
    storage::{FileLocation, HashAlgorithm, StorageName},
    suggestion::{GroupSuggestion, OrganizationSuggestion, UserSuggestion},
    table_index::TableIndex,
    table_info::{TableInfo, TableMeta, TableType},
    table_ref::{TableAlias, TableRef},
    table_resource_draft::TableResourceDraft,
    tag::{FoundTags, Tag, TagDraft},
    task_status::{TaskStatus, TaskStatusDraft, UpdatedTaskStatuses},
    task_text::{EntityType, TaskKey, TaskState, TaskType},
    term_translation::{TermTranslation, TermTranslationDraft},
    text_search::{TextLanguage, TextSearch},
    token_lifetime::TokenLifetime,
    trigger::Trigger,
    unchecked::Unchecked,
    upsert_method::UpsertMethod,
    upserted_records::{DeletedRecords, UpsertedRecords},
    url_type::UrlType,
    user::User,
    user_draft::{UserChanges, UserDraft},
    view_type::ViewType,
    visibility::Visibility,
    vocabulary::Vocabulary,
};

#[macro_use]
mod draft;
#[macro_use]
mod secret_text;
#[macro_use]
mod tolerant_record;

mod account;
mod activity;
mod activity_time;
mod activity_type;
mod any_json;
mod api_key;
mod api_token;
pub mod builders;
mod capacity;
mod change;
mod ckan_version;
mod collaborator;
mod config_option;
mod data_table;
mod datapusher_job;
mod dataset;
mod dataset_draft;
mod dataset_group;
mod dataset_suggestion;
mod dataset_type;
mod delimited_records;
mod draft_error;
mod email_hash;
mod exact_writer;
mod extra;
mod facet_field;
mod facet_limit;
mod field;
mod field_draft;
mod field_path;
mod field_ref;
mod field_type;
mod file;
mod file_hash;
mod file_order;
mod file_owner;
mod follow;
mod found_datasets;
mod found_records;
mod found_resources;
mod function;
mod group;
mod group_dataset;
mod group_draft;
mod group_type;
mod incomplete_record;
mod job;
mod job_id;
mod json_reader;
mod license;
mod license_id;
mod list;
mod locale;
mod media_type_text;
mod members;
mod membership;
mod name;
pub(crate) mod next_page;
mod null;
mod other_fields;
mod parent_group;
mod password;
mod permission;
mod plugin_extras;
mod plugin_name;
mod queue_name;
mod raw_json;
mod record;
mod record_count;
mod record_id;
mod record_order;
mod record_ref;
mod relationship;
mod reordered;
mod reported_version;
mod resource;
mod resource_draft;
mod resource_field;
mod resource_format;
mod resource_type;
mod resource_view;
mod resources;
mod revised_dataset;
mod secret_token;
mod shape_error;
mod site_status;
mod sql_records;
mod state;
mod storage;
mod suggestion;
mod table_index;
mod table_info;
mod table_ref;
mod table_resource_draft;
mod tag;
mod task_status;
mod task_text;
mod term_translation;
mod text_search;
mod token_lifetime;
mod trigger;
mod unchecked;
mod upsert_method;
mod upserted_records;
mod url_type;
mod user;
mod user_draft;
mod view_type;
mod visibility;
mod vocabulary;
