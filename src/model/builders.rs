//! The builders for the documents: [`DatasetDraftBuilder`], [`DatasetChangesBuilder`], [`FieldDraftBuilder`],
//! [`FieldInfoBuilder`], [`GroupDraftBuilder`], [`GroupChangesBuilder`], [`OrganizationDraftBuilder`],
//! [`OrganizationChangesBuilder`], [`ResourceDraftBuilder`], [`ResourceChangesBuilder`], [`TableResourceDraftBuilder`],
//! [`TaskStatusDraftBuilder`], [`TermTranslationDraftBuilder`], [`UserDraftBuilder`], [`UserChangesBuilder`].

pub use crate::model::{
    dataset_draft::{DatasetChangesBuilder, DatasetDraftBuilder},
    field::FieldInfoBuilder,
    field_draft::FieldDraftBuilder,
    group_draft::{GroupChangesBuilder, GroupDraftBuilder, OrganizationChangesBuilder, OrganizationDraftBuilder},
    resource_draft::{ResourceChangesBuilder, ResourceDraftBuilder},
    table_resource_draft::TableResourceDraftBuilder,
    task_status::TaskStatusDraftBuilder,
    term_translation::TermTranslationDraftBuilder,
    user_draft::{UserChangesBuilder, UserDraftBuilder},
};
