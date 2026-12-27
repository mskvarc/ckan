//! The query languages you can write: they're typed, and they print themselves with the right escaping.
//!
//! # Languages
//!
//! [`solr`] is what `package_search` takes.
//!
//! The `DataStore` actions take a [`filter`], and `datastore_search` also takes an order from [`sort`]. [`Sql`] is what
//! `datastore_search_sql` takes.

pub use crate::query::sql::Sql;

pub mod filter;
pub mod solr;
pub mod sort;
mod sql;
