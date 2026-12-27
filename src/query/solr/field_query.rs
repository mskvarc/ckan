//! Queries on one field.

use crate::query::solr::{
    Query,
    Value,
    value::{literal, words},
};
use std::ops::{Bound, RangeBounds};

text_name! {
    /// The name of a field in the search index, such as `res_format`.
    ///
    /// ```
    /// use ckan::query::solr::SolrField;
    ///
    /// let formats = SolrField::from("res_format");
    /// assert_eq!(formats.as_str(), "res_format");
    /// ```
    SolrField
}

/// A field to query, from [`field`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldQuery(SolrField);

/// Starts a query on the field `name`.
///
/// ```
/// use ckan::query::solr::field;
///
/// assert_eq!(
///     field("organization").is("environment-agency").to_string(),
///     r#"organization:"environment-agency""#
/// );
/// assert_eq!(
///     field("res_format").any_of(["CSV", "JSON"]).to_string(),
///     r#"res_format:("CSV" OR "JSON")"#
/// );
/// assert_eq!(
///     field("title").words("air quality").to_string(),
///     "title:(air quality)"
/// );
/// assert_eq!(
///     field("name").starts_with("air-").to_string(),
///     r"name:air\-*"
/// );
/// assert_eq!(
///     field("extras_theme").exists().to_string(),
///     "extras_theme:[* TO *]"
/// );
/// ```
#[must_use]
pub fn field(name: impl Into<SolrField>) -> FieldQuery {
    FieldQuery(name.into())
}

impl FieldQuery {
    /// The field has this value. A field that's searched word by word has to have these words in this order.
    #[must_use]
    pub fn is(self, value: impl Into<Value>) -> Query {
        self.clause(&value.into().to_string())
    }

    /// The field has at least one of these values. With an empty list, it finds nothing.
    #[must_use]
    pub fn any_of(self, values: impl IntoIterator<Item = impl Into<Value>>) -> Query {
        let values: Vec<String> = values.into_iter().map(|value| value.into().to_string()).collect();
        if values.is_empty() {
            return !Query::everything();
        }
        self.clause(&format!("({})", values.join(" OR ")))
    }

    /// The field has all the words of `text`, in any order. It's meant for fields that are searched word by word. A
    /// text without words finds everything.
    #[must_use]
    pub fn words(self, text: &str) -> Query {
        words(text).map_or_else(Query::everything, |words| self.clause(&format!("({words})")))
    }

    /// The field has a value that starts with `start`. The text is compared as it is, capitals included.
    #[must_use]
    pub fn starts_with(self, start: &str) -> Query {
        if start.is_empty() {
            return self.exists();
        }
        self.clause(&format!("{}*", literal(start)))
    }

    /// The field has a value in `range`, such as `10..=20` or `"2025-01-01T00:00:00Z"..`.
    ///
    /// ```
    /// use ckan::query::solr::field;
    /// use jiff::civil::date;
    ///
    /// let year = date(2025, 1, 1).at(0, 0, 0, 0)..date(2026, 1, 1).at(0, 0, 0, 0);
    /// assert_eq!(
    ///     field("metadata_created").range(year).to_string(),
    ///     r#"metadata_created:["2025-01-01T00\:00\:00Z" TO "2026-01-01T00\:00\:00Z"}"#
    /// );
    /// ```
    #[must_use]
    pub fn range<V: Into<Value> + Clone>(self, range: impl RangeBounds<V>) -> Query {
        // Cloned because a range only lends its ends.
        let end = |bound: Bound<&V>| match bound {
            Bound::Included(value) => (value.clone().into().to_string(), true),
            Bound::Excluded(value) => (value.clone().into().to_string(), false),
            Bound::Unbounded => ("*".to_owned(), true),
        };
        let (from, from_included) = end(range.start_bound());
        let (to, to_included) = end(range.end_bound());
        let open = if from_included { '[' } else { '{' };
        let close = if to_included { ']' } else { '}' };
        self.clause(&format!("{open}{from} TO {to}{close}"))
    }

    /// The field has a value, whatever it is.
    #[must_use]
    pub fn exists(self) -> Query {
        self.clause("[* TO *]")
    }

    /// The field compared with something that's already written the way Solr reads it.
    fn clause(&self, condition: &str) -> Query {
        Query::clause(format!("{}:{condition}", literal(self.0.as_str())))
    }
}

#[cfg(test)]
mod tests {
    use crate::query::solr::field;
    use std::ops::Bound;

    #[test]
    fn each_end_of_a_range_is_in_it_or_not() {
        let printed = |range: (Bound<i32>, Bound<i32>)| field("views_total").range(range).to_string();
        assert_eq!(printed((Bound::Included(1), Bound::Included(5))), r#"views_total:["1" TO "5"]"#);
        assert_eq!(printed((Bound::Excluded(1), Bound::Excluded(5))), r#"views_total:{"1" TO "5"}"#);
        assert_eq!(printed((Bound::Unbounded, Bound::Excluded(5))), r#"views_total:[* TO "5"}"#);
        assert_eq!(printed((Bound::Included(-1), Bound::Unbounded)), r#"views_total:["-1" TO *]"#);
    }

    #[test]
    fn the_name_of_a_field_is_escaped_as_a_word_is() {
        assert_eq!(field("extras_update cycle").is("a").to_string(), r#"extras_update\ cycle:"a""#);
    }

    #[test]
    fn a_value_cannot_leave_its_quotation_marks() {
        assert_eq!(field("tags").is(r#"a" OR "b\"#).to_string(), r#"tags:"a\" OR \"b\\""#);
        assert_eq!(field("notes").is("{!join} _query_:x").to_string(), r#"notes:"\{!join} _query_\:x""#);
    }

    #[test]
    fn a_comparison_with_nothing_is_what_its_name_says() {
        assert_eq!(field("tags").any_of([""; 0]).to_string(), "*:* AND -*:*");
        assert_eq!(field("title").words(" - ").to_string(), "*:*");
        assert_eq!(field("name").starts_with("").to_string(), "name:[* TO *]");
    }
}
