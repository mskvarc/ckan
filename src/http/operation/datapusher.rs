//! The operations of the `DataPusher`.

use crate::http::operation::{Requirement, SiteReaction};

pub(super) mod datapusher_status;
pub(super) mod datapusher_submit;

/// What every action of the `DataPusher` needs: the `datapusher` plugin. A site without it refuses the call as an
/// action it doesn't know.
fn datapusher() -> Requirement {
    Requirement::plugin("datapusher", SiteReaction::Refuses)
}
