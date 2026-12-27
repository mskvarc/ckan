//! What a table filter needs from a site, and how the site reads it.

use crate::{
    http::{
        SiteProfile,
        operation::{Requirement, SiteReaction},
    },
    model::CkanVersion,
    query::filter::{DollarNames, Filter, Reach},
};

/// CKAN 2.12, which reads every filter. `reaction` is what an older site does with a filter it doesn't read.
fn every_filter(reaction: SiteReaction) -> Requirement {
    Requirement::since(CkanVersion::new(2, 12, 0), reaction).of_argument("filters")
}

/// What a filter with this reach needs.
pub(crate) fn needed(reach: Reach) -> Option<Requirement> {
    match reach {
        Reach::Everywhere => None,
        Reach::Refused => Some(every_filter(SiteReaction::Refuses)),
        Reach::Misread => Some(every_filter(SiteReaction::Misreads)),
    }
}

/// What the filter of a dump needs. Whatever a site can't read in such a filter, it answers with a page that doesn't
/// say what's wrong, so nothing is sent that it might not read.
pub(crate) fn needed_for_dump(filter: &Filter) -> Option<Requirement> {
    match filter.reach() {
        Reach::Everywhere => {
            let is_same = filter.written_for_dump(DollarNames::Doubled) == filter.written_for_dump(DollarNames::Plain);
            (!is_same).then(|| Requirement::known_release().of_argument("filters"))
        }
        Reach::Refused | Reach::Misread => Some(every_filter(SiteReaction::Misreads)),
    }
}

/// How `site` reads the name of a field that starts with `$`.
///
/// If the release isn't known, the site gets the 2.12 spelling. An older site then has no field of that name, and says
/// so.
pub(crate) fn dollar_names(site: &SiteProfile) -> DollarNames {
    match site.check(&every_filter(SiteReaction::Refuses)) {
        Ok(()) => DollarNames::Doubled,
        Err(_) => DollarNames::Plain,
    }
}

/// Whether `site` is known to read a range in a filter. That's what it takes to start a page after a record.
pub(crate) fn reads_ranges(site: &SiteProfile) -> bool {
    site.check(&every_filter(SiteReaction::Misreads)).is_ok()
}
