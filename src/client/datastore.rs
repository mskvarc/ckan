//! Calls for working with tables.

use crate::{
    client::{Answering, Client, Downloading, ResultOnly, Transport},
    http::{
        download::DatastoreDump,
        operation::{
            DatastoreCreate,
            DatastoreCreateWithResource,
            DatastoreDelete,
            DatastoreDropTable,
            DatastoreFunctionCreate,
            DatastoreFunctionDelete,
            DatastoreInfo,
            DatastoreRecordsDelete,
            DatastoreRecordsDeleteAll,
            DatastoreRunTriggers,
            DatastoreSearch,
            DatastoreSearchCsv,
            DatastoreSearchLists,
            DatastoreSearchSql,
            DatastoreSearchTsv,
            DatastoreUpsert,
            builders::{
                DatastoreCreateBuilder,
                DatastoreCreateWithResourceBuilder,
                DatastoreDeleteBuilder,
                DatastoreDropTableBuilder,
                DatastoreFunctionCreateBuilder,
                DatastoreFunctionDeleteBuilder,
                DatastoreInfoBuilder,
                DatastoreRecordsDeleteAllBuilder,
                DatastoreRecordsDeleteBuilder,
                DatastoreRunTriggersBuilder,
                DatastoreSearchBuilder,
                DatastoreSearchCsvBuilder,
                DatastoreSearchListsBuilder,
                DatastoreSearchSqlBuilder,
                DatastoreSearchTsvBuilder,
                DatastoreUpsertBuilder,
            },
        },
    },
    model::{FunctionName, List, Record, RecordId, TableRef, TableResourceDraft},
    query::{Sql, filter::Filter},
};

/// Calls for working with `DataStore` tables, from [`Client::datastore`]. They need the `datastore` plugin.
///
/// Each one is a builder that ends with `send()`, except [`dump`](Self::dump), which is a download.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     query::filter::field,
/// };
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct Reading {
///     station: String,
///     #[serde(rename = "NO2")]
///     no2: Option<f64>,
/// }
///
/// async fn print<T: Transport>(client: &Client<T>) -> Result<()> {
///     let search = client
///         .datastore()
///         .search("air_quality_2025")
///         .filters(field("station").is("East"));
///     for record in search.pages().try_collect().await? {
///         let reading: Reading = record.read()?;
///         println!("{}: {:?}", reading.station, reading.no2);
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Datastore<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Datastore<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Datastore<'c, T, M> {
        Datastore { client }
    }

    /// Searches a table's records: `datastore_search`.
    ///
    /// CKAN gets the records wrong when the table has a field called `j` (2.10 and 2.11) or `select_cols` (2.12). For a
    /// table like that, use [`search_lists`](Self::search_lists).
    pub fn search(&self, table: impl Into<TableRef>) -> DatastoreSearchBuilder<&'c Client<T, M>> {
        DatastoreSearch::by(self.client, table)
    }

    /// Searches a table's records and returns each as a list of values: `datastore_search` with the format `lists`.
    pub fn search_lists(&self, table: impl Into<TableRef>) -> DatastoreSearchListsBuilder<&'c Client<T, M>> {
        DatastoreSearchLists::by(self.client, table)
    }

    /// Searches a table's records and returns them as comma-separated values: `datastore_search` with the format `csv`.
    pub fn search_csv(&self, table: impl Into<TableRef>) -> DatastoreSearchCsvBuilder<&'c Client<T, M>> {
        DatastoreSearchCsv::by(self.client, table)
    }

    /// Searches a table's records and returns them as tab-separated values: `datastore_search` with the format `tsv`.
    pub fn search_tsv(&self, table: impl Into<TableRef>) -> DatastoreSearchTsvBuilder<&'c Client<T, M>> {
        DatastoreSearchTsv::by(self.client, table)
    }

    /// Runs an SQL query, which can join tables: `datastore_search_sql`. Most sites turn it off.
    pub fn search_sql(&self, query: impl Into<Sql>) -> DatastoreSearchSqlBuilder<&'c Client<T, M>> {
        DatastoreSearchSql::by(self.client, query)
    }

    /// Shows a table's size and fields: `datastore_info`.
    pub fn info(&self, table: impl Into<TableRef>) -> DatastoreInfoBuilder<&'c Client<T, M>> {
        DatastoreInfo::by(self.client, table)
    }

    /// Creates a table for an existing resource, or changes the one it has: `datastore_create`.
    pub fn create(&self, resource: impl Into<RecordId>) -> DatastoreCreateBuilder<&'c Client<T, M>> {
        DatastoreCreate::by(self.client, resource)
    }

    /// Creates a resource whose data is a table: `datastore_create` with a resource.
    pub fn create_with_resource<'r>(&self, resource: &'r TableResourceDraft) -> DatastoreCreateWithResourceBuilder<'r, &'c Client<T, M>> {
        DatastoreCreateWithResource::by(self.client, resource)
    }

    /// Adds records to a table, or changes the ones already there: `datastore_upsert`.
    pub fn upsert(&self, resource: impl Into<RecordId>, records: impl Into<List<Record>>) -> DatastoreUpsertBuilder<&'c Client<T, M>> {
        DatastoreUpsert::by(self.client, resource, records)
    }

    /// Deletes the records in a table that match a filter: `datastore_delete`, which every release has.
    ///
    /// A filter is never empty, so this call can't delete everything: one made from an empty list deletes nothing.
    pub fn delete_records(&self, resource: impl Into<RecordId>, filter: impl Into<Filter>) -> DatastoreDeleteBuilder<&'c Client<T, M>> {
        DatastoreDelete::by(self.client, resource, filter)
    }

    /// Drops a resource's table, **with all its records and its data dictionary**: `datastore_delete` without a filter.
    pub fn drop_table(&self, resource: impl Into<RecordId>) -> DatastoreDropTableBuilder<&'c Client<T, M>> {
        DatastoreDropTable::by(self.client, resource)
    }

    /// Deletes the records in a table that match a filter, with an action that never drops the table:
    /// `datastore_records_delete`. Needs CKAN 2.11.
    pub fn records_delete(&self, resource: impl Into<RecordId>, filter: impl Into<Filter>) -> DatastoreRecordsDeleteBuilder<&'c Client<T, M>> {
        DatastoreRecordsDelete::by(self.client, resource, filter)
    }

    /// Deletes **every record** in a table but keeps the table: `datastore_records_delete` with an empty filter. Needs
    /// CKAN 2.11.
    pub fn records_delete_all(&self, resource: impl Into<RecordId>) -> DatastoreRecordsDeleteAllBuilder<&'c Client<T, M>> {
        DatastoreRecordsDeleteAll::by(self.client, resource)
    }

    /// Creates a function that a table can use as a trigger: `datastore_function_create`. Sysadmins only.
    pub fn function_create(&self, name: impl Into<FunctionName>, definition: impl Into<Sql>) -> DatastoreFunctionCreateBuilder<&'c Client<T, M>> {
        DatastoreFunctionCreate::by(self.client, name, definition)
    }

    /// Deletes a function: `datastore_function_delete`. Sysadmins only.
    pub fn function_delete(&self, name: impl Into<FunctionName>) -> DatastoreFunctionDeleteBuilder<&'c Client<T, M>> {
        DatastoreFunctionDelete::by(self.client, name)
    }

    /// Calls a table's triggers for every record in it: `datastore_run_triggers`. Sysadmins only.
    ///
    /// **Don't call it on CKAN 2.12.2**: it changes no record there and leaves the table locked, so every later call
    /// that writes to it hangs.
    pub fn run_triggers(&self, resource: impl Into<RecordId>) -> DatastoreRunTriggersBuilder<&'c Client<T, M>> {
        DatastoreRunTriggers::by(self.client, resource)
    }
}

impl<'c, T: Transport, M: Answering> Datastore<'c, T, M> {
    /// Downloads a table as a file, whatever its size. Name the resource or an alias to get CSV, or pass a
    /// [`DatastoreDump`] to say what you want.
    ///
    /// ```
    /// use anyhow::Result;
    /// use ckan::{
    ///     client::{Client, StreamingTransport},
    ///     http::download::{DatastoreDump, DumpFormat},
    /// };
    ///
    /// async fn size<T: StreamingTransport>(client: &Client<T>) -> Result<usize> {
    ///     let dump = DatastoreDump::builder("air_quality_2025")
    ///         .format(DumpFormat::Json)
    ///         .build();
    ///     let mut file = client.datastore().dump(dump).stream().await?;
    ///     let mut size = 0;
    ///     while let Some(piece) = file.next().await {
    ///         size += piece?.len();
    ///     }
    ///     Ok(size)
    /// }
    /// ```
    pub fn dump(&self, dump: impl Into<DatastoreDump>) -> Downloading<'c, T, DatastoreDump, M> {
        self.client.download(dump.into())
    }
}
