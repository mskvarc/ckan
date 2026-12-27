//! SQL that you write yourself.

text_name! {
    /// SQL, kept the way you wrote it.
    ///
    /// A resource's table is named after the resource's id. That name needs quotation marks because of the `-` in it,
    /// and so does a field name with anything but lowercase letters, digits and `_`.
    ///
    /// ```
    /// use ckan::query::Sql;
    ///
    /// let query = Sql::from(
    ///     r#"SELECT station, avg("NO2") FROM "1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4" GROUP BY station"#,
    /// );
    /// assert!(query.as_str().starts_with("SELECT"));
    /// ```
    ///
    /// Nothing is escaped, so never let somebody else's text become part of it. A [`filter`](crate::query::filter)
    /// takes any text.
    Sql
}
