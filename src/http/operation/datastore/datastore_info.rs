//! `datastore_info`: a table's size and fields.

use crate::{
    http::operation::{Requirement, SiteReaction, datastore::datastore},
    model::{CkanVersion, TableInfo, TableRef},
};

operation! {
    /// Shows a table's size and fields.
    ///
    /// Calls the `datastore_info` action. You need to be allowed to see the resource.
    ///
    /// ```
    /// use ckan::http::operation::DatastoreInfo;
    ///
    /// let info = DatastoreInfo::builder("air_quality_2025").build();
    /// # let _ = info;
    /// ```
    DatastoreInfo, DatastoreInfoBuilder: "datastore_info" -> TableInfo;
    start {
        /// The table, by its resource or an alias.
        id: TableRef,
    }
    optional {
        /// Returns `meta`: the table's size, its number of records and its aliases. CKAN does this by default. Leaving
        /// it out needs CKAN 2.12, because an older site returns it anyway.
        #[switch(with_meta, without_meta, IncludeMeta, SetIncludeMeta)]
        include_meta: bool,
        /// Returns the `schema` of each field, which is how the database stores it. CKAN does this by default. Leaving
        /// it out needs CKAN 2.12, because an older site returns it anyway.
        #[switch(with_fields_schema, without_fields_schema, IncludeFieldsSchema, SetIncludeFieldsSchema)]
        include_fields_schema: bool,
    }
    requirement |call| datastore()
        .and(leaving_out(call.include_meta, "include_meta"))
        .and(leaving_out(call.include_fields_schema, "include_fields_schema"));
}

/// What a call needs to leave out the part that `argument` stands for.
fn leaving_out(included: Option<bool>, argument: &'static str) -> Option<Requirement> {
    let needed = || Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads);
    (included == Some(false)).then(|| needed().of_argument(argument))
}
