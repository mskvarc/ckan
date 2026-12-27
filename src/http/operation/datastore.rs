//! Operations on `DataStore` tables.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::{CkanVersion, RecordCount},
};

#[macro_use]
mod search;

pub(super) mod datastore_create;
pub(super) mod datastore_create_with_resource;
pub(super) mod datastore_delete;
pub(super) mod datastore_drop_table;
pub(super) mod datastore_function_create;
pub(super) mod datastore_function_delete;
pub(super) mod datastore_info;
pub(super) mod datastore_records_delete;
pub(super) mod datastore_records_delete_all;
pub(super) mod datastore_run_triggers;
pub(super) mod datastore_search;
pub(super) mod datastore_search_csv;
pub(super) mod datastore_search_lists;
pub(super) mod datastore_search_sql;
pub(super) mod datastore_search_tsv;
pub(super) mod datastore_upsert;

/// What every action on tables needs: the `datastore` plugin. A site without it refuses the call as an action it
/// doesn't know.
fn datastore() -> Requirement {
    Requirement::plugin("datastore", SiteReaction::Refuses)
}

/// What the `datastore_records_delete` action needs: CKAN 2.11 and the plugin.
fn records_delete() -> Requirement {
    datastore().and(Requirement::since(CkanVersion::new(2, 11, 0), SiteReaction::Refuses))
}

/// What the choice of when to count needs. An older site takes counting in the background to mean no count at all.
fn counting(count: Option<RecordCount>) -> Option<Requirement> {
    match count? {
        RecordCount::Skip | RecordCount::Now => None,
        RecordCount::Background => Some(Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads).of_argument("calculate_record_count")),
    }
}
