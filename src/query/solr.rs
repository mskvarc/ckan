//! Queries for a site's search index, which is Solr.
//!
//! `package_search` takes a [`Query`] as `q`, any number of them as filters, and a [`Sort`] for the order. Text is
//! escaped, so a title with a colon or a quotation mark in it is found and doesn't change the query.
//!
//! ```
//! use ckan::query::solr::{Query, field, text};
//!
//! let query = text("air quality") & !field("tags").is("deprecated");
//! assert_eq!(
//!     query.to_string(),
//!     r#"(air quality) AND *:* AND -tags:"deprecated""#
//! );
//!
//! let recent = field("metadata_modified").range("2025-01-01T00:00:00Z"..);
//! assert_eq!(
//!     recent.to_string(),
//!     r#"metadata_modified:["2025-01-01T00\:00\:00Z" TO *]"#
//! );
//!
//! // Whatever the types don't cover, you write by hand.
//! let near = Query::verbatim(r#"title:"air report"~3"#);
//! assert_eq!(near.to_string(), r#"title:"air report"~3"#);
//! ```
//!
//! # Queries
//!
//! [`Query`], [`text`], [`field`], [`FieldQuery`], [`SolrField`], [`Value`].
//!
//! # Orders
//!
//! [`Sort`], [`Order`], [`Direction`].
//!
//! # Fields
//!
//! The index has a dataset's fields under their own names, such as `name`, `title`, `notes`, `author`, `license_id` and
//! `metadata_modified`. Others have a name made for the index:
//!
//! | Field | What it holds |
//! | --- | --- |
//! | `organization`, `groups`, `tags` | names |
//! | `dataset_type` | the dataset's type |
//! | `title_string` | the title as one value, to compare or sort by |
//! | `res_name`, `res_description`, `res_format`, `res_url`, `res_type` | what the resources have in these fields |
//! | `extras_` and a key | an extra. In the key, CKAN leaves out anything that isn't an ASCII letter, a digit, `_` or `-` |
//! | `vocab_` and a vocabulary's name | the tags of that vocabulary |
//!
//! A field of kind `text`, such as `title` and `notes`, is searched word by word. A field of kind `string`, such as
//! `name`, `tags` and `res_format`, has to match as a whole.

pub use crate::query::solr::{
    field_query::{FieldQuery, SolrField, field},
    order::{Direction, Order, Sort},
    query::{Query, text},
    value::Value,
};

mod field_query;
mod order;
mod query;
mod value;
