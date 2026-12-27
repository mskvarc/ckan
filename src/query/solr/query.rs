//! Queries, and how to combine them.

use crate::query::solr::value::words;
use serde::{Serialize, Serializer};
use std::ops::{BitAnd, BitOr, Not};

/// A query for the search index.
///
/// Combine queries with `&`, `|` and `!`, or any number of them with [`all`](Self::all) and [`any`](Self::any).
/// `Display` writes the text that's sent.
///
/// ```
/// use ckan::query::solr::{field, text};
///
/// let either = field("res_format").is("CSV") | field("res_format").is("JSON");
/// assert_eq!(
///     (text("air") & either).to_string(),
///     r#"(air) AND (res_format:"CSV" OR res_format:"JSON")"#
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display)]
#[display("{text}")]
pub struct Query {
    /// The query as it's sent.
    text: String,
    /// What the query is made of.
    form: Form,
}

/// What a query is made of, which decides whether it needs brackets inside another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Form {
    /// One clause.
    Clause,
    /// Several clauses joined with `AND`.
    All,
    /// Several clauses joined with `OR`.
    Any,
    /// Words, or a query you wrote by hand.
    Loose,
}

/// Finds the datasets that have all or most of the words of `text`, in any order.
///
/// CKAN looks in the name, the title, the tags, the groups and every other text of a dataset and its resources.
/// Datasets with a word in the title come first. Every character is taken literally. A word without a letter or a digit
/// is left out, and a text without words finds everything.
///
/// ```
/// use ckan::query::solr::text;
///
/// assert_eq!(text("ratio 1:2 (C++)").to_string(), r"ratio 1\:2 \(C\+\+\)");
/// assert_eq!(text("this OR that").to_string(), r"this \OR that");
/// assert_eq!(text("").to_string(), "*:*");
/// ```
#[must_use]
pub fn text(text: &str) -> Query {
    words(text).map_or_else(Query::everything, |text| Query { text, form: Form::Loose })
}

impl Query {
    /// Finds every dataset.
    #[must_use]
    pub fn everything() -> Query {
        Query::clause("*:*".to_owned())
    }

    /// A query in Solr's own language, exactly as you write it.
    ///
    /// Nothing in it is escaped, so keep out any text that somebody else typed.
    #[must_use]
    pub fn verbatim(text: impl Into<String>) -> Query {
        Query {
            text: text.into(),
            form: Form::Loose,
        }
    }

    /// Finds what every one of `queries` finds. With an empty list, it finds everything.
    #[must_use]
    pub fn all(queries: impl IntoIterator<Item = Query>) -> Query {
        queries.into_iter().reduce(Query::bitand).unwrap_or_else(Query::everything)
    }

    /// Finds what at least one of `queries` finds. With an empty list, it finds nothing.
    #[must_use]
    pub fn any(queries: impl IntoIterator<Item = Query>) -> Query {
        queries.into_iter().reduce(Query::bitor).unwrap_or_else(|| !Query::everything())
    }

    /// A query with one clause.
    pub(super) const fn clause(text: String) -> Query {
        Query { text, form: Form::Clause }
    }

    /// Two queries joined with `operator`, which makes a query of the form `form`.
    fn joined(self, operator: &str, form: Form, other: Query) -> Query {
        Query {
            text: format!("{} {operator} {}", self.part_of(form), other.part_of(form)),
            form,
        }
    }

    /// The query as a part of another one of the form `form`, in brackets if it needs them.
    fn part_of(self, form: Form) -> String {
        if self.form == Form::Clause || self.form == form {
            self.text
        } else {
            format!("({})", self.text)
        }
    }
}

impl BitAnd for Query {
    type Output = Query;

    fn bitand(self, other: Query) -> Query {
        self.joined("AND", Form::All, other)
    }
}

impl BitOr for Query {
    type Output = Query;

    fn bitor(self, other: Query) -> Query {
        self.joined("OR", Form::Any, other)
    }
}

impl Not for Query {
    type Output = Query;

    /// Finds everything the query doesn't find. Solr finds nothing with a part that only excludes, so a query for
    /// everything goes in front of it.
    fn not(self) -> Query {
        Query {
            text: format!("*:* AND -{}", self.part_of(Form::Clause)),
            form: Form::All,
        }
    }
}

// No derive can write a struct as its text.
impl Serialize for Query {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use crate::query::solr::{Query, field, text};

    #[test]
    fn a_part_gets_brackets_only_where_it_needs_them() {
        let [a, b, c] = ["a", "b", "c"].map(|name| field("tags").is(name));
        let printed = |query: Query| query.to_string().replace("tags:", "").replace('"', "");
        assert_eq!(printed(a.clone() & b.clone() & c.clone()), "a AND b AND c");
        assert_eq!(printed(a.clone() & (b.clone() | c.clone())), "a AND (b OR c)");
        assert_eq!(printed((a.clone() & b.clone()) | c.clone()), "(a AND b) OR c");
        assert_eq!(printed(!a.clone()), "*:* AND -a");
        assert_eq!(printed(!(a.clone() | b.clone())), "*:* AND -(a OR b)");
        assert_eq!(printed(a.clone() | !b), "a OR (*:* AND -b)");
        assert_eq!(printed(text("x y") | a.clone()), "(x y) OR a");
        assert_eq!(printed(Query::verbatim("x~2") & a), "(x~2) AND a");
        assert_eq!(printed(!!c), "*:* AND -(*:* AND -c)");
    }

    #[test]
    fn a_list_of_queries_without_any_is_what_its_name_says() {
        assert_eq!(Query::all([]).to_string(), "*:*");
        assert_eq!(Query::any([]).to_string(), "*:* AND -*:*");
        assert_eq!(Query::any([text("a")]).to_string(), "a");
    }

    #[test]
    fn every_character_solr_gives_a_meaning_is_escaped_in_words() {
        let typed = r#"a+ -b c&&d e||f !g (h) {i} [j] ^k "l" ~m n* o? p:q \r /s"#;
        assert_eq!(
            text(typed).to_string(),
            r#"a\+ \-b c\&\&d e\|\|f \!g \(h\) \{i\} \[j\] \^k \"l\" \~m n\* o\? p\:q \\r \/s"#
        );
        assert_eq!(text("AND a NOT b or OR").to_string(), r"\AND a \NOT b or \OR");
    }

    #[test]
    fn words_that_no_text_is_found_by_are_left_out() {
        assert_eq!(text(" - air & water -- ").to_string(), "air water");
        assert_eq!(text("***").to_string(), "*:*");
        assert_eq!(text("ovzdušie 空気").to_string(), "ovzdušie 空気");
    }
}
