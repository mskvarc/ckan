//! Filters that say which records of a table a call is about.
//!
//! `datastore_search` takes a [`SearchFilter`], and the actions that delete records take a [`Filter`]. You make both by
//! comparing a [`field`] with a [`Value`]. Join two filters with `&` when a record has to match both, or with `|` when
//! it's enough to match one.
//!
//! ```
//! use ckan::query::filter::field;
//!
//! let filter = field("station").any_of(["East", "West"]) & field("NO2").gte(40);
//! assert_eq!(
//!     filter.to_string(),
//!     r#"{"station":["East","West"],"NO2":{"gte":40}}"#
//! );
//!
//! let either = field("status").is("open") | field("year").gt(2024);
//! assert_eq!(
//!     either.to_string(),
//!     r#"{"$or":[{"status":"open"},{"year":{"gt":2024}}]}"#
//! );
//! ```
//!
//! # Filters
//!
//! [`Filter`], [`SearchFilter`], [`field`], [`FieldFilter`], [`Value`].
//!
//! # Releases
//!
//! Every release can compare a field with one value or several, and join such comparisons with `&` as long as they're
//! about different fields. Everything else needs CKAN 2.12: [`gt`](FieldFilter::gt), [`gte`](FieldFilter::gte),
//! [`lt`](FieldFilter::lt), [`lte`](FieldFilter::lte), `|`, a list of filters, and two comparisons of the same field.
//! An older site fails on these or finds nothing, so the client doesn't send it a call with such a filter. If the
//! site's release is unknown, such a call is only sent when an older site would refuse the filter.
//!
//! # A filter is never empty
//!
//! To CKAN, a filter without a condition matches every record, so a call that deletes records would then delete all of
//! them. No [`Filter`] is ever without a condition. If you make one from an empty list, with
//! [`any_of`](FieldFilter::any_of) or [`Filter::any_of`], it matches no record. If a record has to match every filter
//! in a list that can turn out empty, joining them gives you an `Option`, which a call that deletes doesn't take:
//!
//! ```
//! use ckan::query::filter::{Filter, field};
//! use std::ops::BitAnd;
//!
//! let chosen: Vec<Filter> = Vec::new();
//! assert_eq!(chosen.into_iter().reduce(BitAnd::bitand), None);
//!
//! let none: [&str; 0] = [];
//! assert_eq!(field("station").any_of(none).to_string(), r#"{"_id":null}"#);
//! ```
//!
//! # What you can't compare
//!
//! You can't filter for an empty field or for the opposite of a condition, and a JSON field can't be compared at all.
//! [`Sql`](crate::query::Sql) can do all of that.

#[cfg(any(feature = "http", test))]
pub(crate) use crate::query::filter::older_sites::Reach;
pub(crate) use crate::query::filter::written::DollarNames;
pub use crate::query::filter::{
    condition::Filter,
    field_filter::{FieldFilter, field},
    search_filter::SearchFilter,
    value::Value,
};

mod condition;
mod field_filter;
#[cfg(any(feature = "http", test))]
mod older_sites;
mod search_filter;
mod value;
mod written;
