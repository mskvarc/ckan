//! The names of tables.

text_name! {
    /// Another name for a table, which you can read it by. A table can have several, but no two tables on a site can
    /// share one.
    ///
    /// ```
    /// use ckan::model::TableAlias;
    ///
    /// let alias = TableAlias::from("air_quality_2025");
    /// assert_eq!(alias.as_str(), "air_quality_2025");
    /// ```
    ///
    /// CKAN refuses an alias that starts with `_`, or that has a quotation mark or `%` in it.
    TableAlias
}

record_ref! {
    /// A `DataStore` table for a call to read, by the id of its resource or an alias.
    ///
    /// Calls that write take only the id.
    ///
    /// ```
    /// use ckan::model::{TableAlias, TableRef};
    ///
    /// let alias = TableAlias::from("air_quality_2025");
    /// assert_eq!(
    ///     TableRef::from(&alias),
    ///     TableRef::from("air_quality_2025")
    /// );
    /// ```
    TableRef, from TableAlias
}
