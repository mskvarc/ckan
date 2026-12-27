//! `datastore_search_sql`: records found with an SQL query.

use crate::{http::operation::datastore::datastore, model::SqlRecords, query::Sql};

operation! {
    /// Sends the `DataStore` an SQL query, which can join tables.
    ///
    /// Calls the `datastore_search_sql` action. You need to be allowed to see the resources of all the tables in the
    /// query. Most sites turn this action off, and then answer as if they'd never heard of it.
    ///
    /// The query is a single `SELECT`, and it may only call functions that the site allows. A site returns at most
    /// 32000 records, unless it's configured differently.
    ///
    /// ```
    /// use ckan::{http::operation::DatastoreSearchSql, query::Sql};
    ///
    /// let search = DatastoreSearchSql::builder(
    ///     r#"SELECT station, max("NO2") FROM "1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4" GROUP BY station"#,
    /// )
    /// .build();
    /// # let _ = search;
    /// ```
    DatastoreSearchSql, DatastoreSearchSqlBuilder: "datastore_search_sql" -> SqlRecords;
    start {
        /// The query.
        sql: Sql,
    }
    requirement |_call| datastore();
}
