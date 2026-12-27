//! A whole table as a file.

use crate::{
    http::{
        SiteProfile,
        download::Download,
        operation::{Requirement, SiteReaction},
        table_filter::{dollar_names, needed_for_dump},
    },
    model::{FieldRef, List, TableRef},
    query::{
        filter::Filter,
        sort::{Order, Sort},
    },
};

/// A table as a file, whatever its size.
///
/// You need to be allowed to see the resource. The site reads the table piece by piece, so a dump is the way to get a
/// large one, and [`stream`](crate::client::Downloading::stream) doesn't hold it in memory either. A text file has the
/// field names in its first line, and each record starts with its `_id` unless your [`fields`](Self::builder) say
/// otherwise.
///
/// For the whole table as CSV, the name of a resource or an alias is enough. If you want anything else, tell the
/// builder:
///
/// ```
/// use ckan::{
///     http::{
///         ApiEndpoint,
///         download::{DatastoreDump, DumpFormat},
///     },
///     query::filter::field,
/// };
///
/// let dump = DatastoreDump::builder("air_quality_2025")
///     .format(DumpFormat::Tsv)
///     .filters(field("station").is("East"))
///     .fields(["measured", "NO2"])
///     .build();
/// let endpoint = ApiEndpoint::builder()
///     .base_url("https://data.example.org".parse()?)
///     .build()?;
/// assert_eq!(
///     endpoint.download_request(&dump)?.uri(),
///     concat!(
///         "https://data.example.org/datastore/dump/air_quality_2025?format=tsv",
///         "&filters=%7B%22station%22%3A%22East%22%7D&fields=measured%2CNO2",
///     )
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// CKAN answers with a page and status 404 when there's no such table or you're not allowed to see it, and with status
/// 500 when a field doesn't exist. If something goes wrong later, the file ends too early with no sign of it.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add arguments.
#[derive(Debug, Clone, PartialEq, Eq, bon::Builder)]
#[non_exhaustive]
pub struct DatastoreDump {
    /// The table, by its resource or an alias.
    #[builder(start_fn, into)]
    table: TableRef,
    /// The format, CSV by default.
    format: Option<DumpFormat>,
    /// Only the records that match. Some filters need CKAN 2.12, as [`query::filter`](crate::query::filter) explains. A
    /// filter on `_id`, or on a field whose name starts with `$`, is written differently for each release, so it's only
    /// sent to a site whose release is known.
    filters: Option<Filter>,
    /// The fields, in this order. CKAN reads a name with a comma in it as two names.
    #[builder(into)]
    fields: Option<List<FieldRef>>,
    /// The order of the records. By default it's by `_id`. Records that are equal are sorted by `_id`. CKAN can't find
    /// a field with a comma in its name.
    #[builder(into)]
    sort: Option<Sort>,
    /// The most records to put in the file.
    limit: Option<u64>,
    /// How many records to skip at the start.
    offset: Option<u64>,
    /// Starts the file with a byte order mark, which tells some programs that it's UTF-8.
    #[builder(with = || true)]
    bom: Option<bool>,
}

/// The format of a dump.
///
/// The enum is exhaustive: CKAN has these and refuses anything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, derive_more::Display)]
pub enum DumpFormat {
    /// Comma-separated values.
    #[default]
    #[display("csv")]
    Csv,
    /// Tab-separated values.
    #[display("tsv")]
    Tsv,
    /// An object with the `fields`, and with the `records` as lists of values.
    #[display("json")]
    Json,
    /// A `row` element for each record, with an element in it for each field. If a field's name can't be the name of an
    /// element, CKAN writes it without whatever is wrong with it.
    #[display("xml")]
    Xml,
}

// No derive can turn the name of a table into a dump of all of it.
impl<R: Into<TableRef>> From<R> for DatastoreDump {
    fn from(table: R) -> DatastoreDump {
        DatastoreDump::builder(table).build()
    }
}

impl Download for DatastoreDump {
    fn path(&self) -> Vec<&str> {
        vec!["datastore", "dump", self.table.as_str()]
    }

    fn query(&self, site: &SiteProfile) -> Vec<(&'static str, String)> {
        let filters = self.filters.as_ref().map(|filters| filters.written_for_dump(dollar_names(site)));
        let fields = self.fields.as_ref().filter(|fields| !fields.as_slice().is_empty()).map(|fields| {
            let names: Vec<&str> = fields.as_slice().iter().map(FieldRef::as_str).collect();
            names.join(",")
        });
        // Cloned to add one last field to sort by: the site reads the table page by page, so no two records may be
        // equal.
        let sort = self.sort.clone().map(|sort| sort.then(Order::ascending("_id")));
        let arguments = [
            ("format", self.format.map(|format| format.to_string())),
            ("filters", filters.map(|filters| filters.to_string())),
            ("fields", fields),
            ("sort", sort.map(|sort| sort.to_string())),
            ("limit", self.limit.map(|limit| limit.to_string())),
            ("offset", self.offset.map(|offset| offset.to_string())),
            ("bom", self.bom.map(|bom| bom.to_string())),
        ];
        arguments.into_iter().filter_map(|(name, value)| Some((name, value?))).collect()
    }

    fn requirement(&self) -> Requirement {
        Requirement::plugin("datastore", SiteReaction::Refuses).and(self.filters.as_ref().and_then(needed_for_dump))
    }
}
