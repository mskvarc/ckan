//! Operations on files.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::CkanVersion,
};

pub(super) mod file_create;
pub(super) mod file_delete;
pub(super) mod file_owner_scan;
pub(super) mod file_owner_scan_self;
pub(super) mod file_ownership_transfer;
pub(super) mod file_pin;
pub(super) mod file_register;
pub(super) mod file_rename;
pub(super) mod file_show;
pub(super) mod file_unpin;

/// What every action on files needs: CKAN 2.12. An older site refuses the call as an action it doesn't know.
fn files_of_ckan() -> Requirement {
    Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Refuses)
}
