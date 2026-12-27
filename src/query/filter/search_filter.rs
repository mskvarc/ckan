//! What a search takes instead of a filter.

use crate::{
    model::{NextPage, RawJson},
    query::filter::{DollarNames, Filter},
};
use jstrict::Value as Json;
use serde::{Serialize, Serializer};

/// The records a search looks for in a table: those that match a [`Filter`], or at least one of several.
///
/// You can make it from one filter, or from anything you can iterate over that holds filters. A list with more than one
/// needs CKAN 2.12. An empty list finds nothing.
///
/// ```
/// use ckan::query::filter::{SearchFilter, field};
///
/// let one = SearchFilter::from(field("station").is("East"));
/// let several = SearchFilter::from([field("station").is("East"), field("NO2").gt(40)]);
/// assert_eq!(
///     serde_json::to_string(&[one, several])?,
///     r#"[{"station":"East"},[{"station":"East"},{"NO2":{"gt":40}}]]"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// Only a search takes a list. A call that deletes records takes a [`Filter`], and CKAN refuses a list there. To make
/// one filter out of several, use [`Filter::any_of`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SearchFilter {
    /// The filters you gave, or `None` when there's only the start of a page.
    pub(super) filters: Option<Vec<Filter>>,
    /// Where the page starts, when walking through a table.
    pub(super) page: Option<NextPage>,
}

impl SearchFilter {
    /// The filter, written for a site that reads field names as `names` says.
    pub(crate) fn written(&self, names: DollarNames) -> RawJson {
        match (self.filters.as_deref(), &self.page) {
            (Some(filters @ [_, _, ..]), None) => {
                let filters = filters.iter().map(|filter| filter.written(names).into_json());
                RawJson::from_json(Json::Array(filters.collect()))
            }
            _ => self.joined().written(names),
        }
    }

    /// The filters and the start of the page, joined into one filter.
    pub(super) fn joined(&self) -> Filter {
        // Cloned because a filter is written for each call, and the search keeps its own.
        let page = self.page.clone().map(Filter::from);
        let filters = self.filters.clone().map(Filter::any_of);
        match (filters, page) {
            (Some(filters), Some(page)) => filters & page,
            (Some(only), None) | (None, Some(only)) => only,
            (None, None) => Filter::nothing(),
        }
    }
}

// No derive can make a list out of one filter.
impl From<Filter> for SearchFilter {
    fn from(filter: Filter) -> SearchFilter {
        SearchFilter::from([filter])
    }
}

// No derive can convert everything that holds filters.
impl<I: IntoIterator<Item = Filter>> From<I> for SearchFilter {
    fn from(filters: I) -> SearchFilter {
        SearchFilter {
            filters: Some(filters.into_iter().collect()),
            page: None,
        }
    }
}

// No derive can write one filter differently from several.
impl Serialize for SearchFilter {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.written(DollarNames::Doubled).serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        model::{NextPage, RawJson},
        query::filter::{DollarNames, Filter, Reach, SearchFilter, field},
    };

    fn page(text: &str) -> NextPage {
        text.parse::<RawJson>().unwrap().read_exactly().unwrap()
    }

    #[test]
    fn a_list_of_filters_is_a_list_only_when_there_are_several() {
        let written = |filters: Vec<Filter>| {
            let search = SearchFilter::from(filters);
            (search.written(DollarNames::Doubled).to_string(), search.reach())
        };
        let (a, b) = (field("a").is(1), field("$b").gt(2));
        assert_eq!(written(vec![]), (r#"{"_id":null}"#.to_owned(), Reach::Everywhere));
        assert_eq!(written(vec![a.clone()]), (r#"{"a":1}"#.to_owned(), Reach::Everywhere));
        assert_eq!(written(vec![a, b]), (r#"[{"a":1},{"$$b":{"gt":2}}]"#.to_owned(), Reach::Misread));
    }

    #[test]
    fn each_page_takes_the_place_of_the_one_before() {
        let (first, second) = (page(r#"{"_id":{"gt":10}}"#), page(r#"{"_id":{"gt":20}}"#));
        let alone = SearchFilter::from_page(None, first.clone());
        let alone = SearchFilter::from_page(Some(alone), second.clone());
        assert_eq!(serde_json::to_string(&alone).unwrap(), r#"{"_id":{"gt":20}}"#);

        let search = SearchFilter::from([field("a").is(1), field("a").is(2)]);
        let search = SearchFilter::from_page(Some(search), first);
        let search = SearchFilter::from_page(Some(search), second);
        assert_eq!(serde_json::to_string(&search).unwrap(), r#"{"$or":[{"a":1},{"a":2}],"_id":{"gt":20}}"#);
        let nothing = SearchFilter::from_page(Some(SearchFilter::from([])), page(r#"{"_id":{"lt":5}}"#));
        assert_eq!(serde_json::to_string(&nothing).unwrap(), r#"{"_id":null}"#);
    }
}
