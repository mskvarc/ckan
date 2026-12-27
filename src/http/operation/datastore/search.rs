//! What the four `datastore_search` operations have in common, written once.

use serde::Serialize;

/// The format of the records in an answer, which decides what an operation returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum RecordsFormat {
    /// A list of values for each record.
    Lists,
    /// One comma-separated text.
    Csv,
    /// One tab-separated text.
    Tsv,
}

/// Generates a `datastore_search` operation: `$name`, whose answer has the records as `$records`.
///
/// `$format` is the format to ask for. Without one, CKAN returns an object for each record. The doc comment written
/// first goes on the struct.
///
/// For the records that `full_text` finds, CKAN returns every field but names only the ones in `fields`. That's fine
/// for an object, which has its own names. A text doesn't, so there you can't use the two together. A search for lists
/// has no `full_text` at all: with `fields` CKAN returns the wrong values, and without it the call fails.
///
/// A file that uses the macro has to import `FoundRecords`. The docs of `send()` show the type the way it's written
/// here, so it's written without its path.
macro_rules! search_operation {
    ($(#[doc = $doc:literal])* $name:ident, $builder:ident -> $records:ty;) => {
        search_operation! {
            @define [$($doc)*] $name, $builder -> $records, []
            [
                /// Only records with these words in any field, even if `q` has others for single fields. CKAN then
                /// returns every field, whatever `fields` says.
                #[builder(into)]
                full_text: String,
            ]
            []
        }
    };
    ($(#[doc = $doc:literal])* $name:ident, $builder:ident -> $records:ty, Lists;) => {
        search_operation! { @define [$($doc)*] $name, $builder -> $records, [Lists] [] [] }
    };
    ($(#[doc = $doc:literal])* $name:ident, $builder:ident -> $records:ty, $format:ident;) => {
        search_operation! {
            @define [$($doc)*] $name, $builder -> $records, [$format]
            [
                /// Only records with these words in any field, even if `q` has others for single fields. You can't use
                /// it together with `fields`: CKAN would return every field but name only those.
                #[unless(Fields, any_field, FullText, SetFullText)]
                #[builder(into)]
                full_text: String,
            ]
            [
                ///
                /// You can't use it together with `full_text`.
                #[unless(FullText, only_fields, Fields, SetFields)]
            ]
        }
    };
    (
        @define [$($doc:literal)*] $name:ident, $builder:ident -> $records:ty, [$($format:ident)?]
        [$($full_text:tt)*] [$($of_fields:tt)*]
    ) => {
        operation! {
            $(#[doc = $doc])*
            $name, $builder: "datastore_search" -> FoundRecords<$records>;
            start {
                /// The table, by its resource or an alias.
                resource_id: $crate::model::TableRef,
            }
            $(constant {
                /// The format of the records.
                records_format: $crate::http::operation::datastore::search::RecordsFormat =
                    $crate::http::operation::datastore::search::RecordsFormat::$format,
            })?
            optional {
                /// Only records that match one [`Filter`](crate::query::filter::Filter), or at least one from a list of
                /// them. Some filters need CKAN 2.12, as [`query::filter`](crate::query::filter) explains.
                #[builder(into)]
                filters: $crate::query::filter::SearchFilter,
                /// Only records with these words, in any field or in particular ones. The best matches come first,
                /// unless `sort` says otherwise, and each record gets an extra field, `rank`.
                #[builder(into)]
                q: $crate::model::TextSearch,
                $($full_text)*
                /// Reads the text you search for as plain words, and a record has to have all of them. CKAN does this
                /// by default. The opposite reads `PostgreSQL` operators in the text, such as `&`, `|`, `!` and `:*`
                /// for the start of a word, and then a text that isn't such an expression is an error.
                #[switch(taking_words, with_operators, Plain, SetPlain)]
                plain: bool,
                /// The language of the words, which decides which forms of a word count as the same. It's English
                /// unless the site is configured differently.
                #[builder(into)]
                language: $crate::model::TextLanguage,
                /// Leaves out records that are equal in every field you get back, so it needs `fields` without `_id`.
                /// Before CKAN 2.12, a site first takes `limit` records and then leaves out the equal ones, so a page
                /// can be shorter even though there are more. From 2.12 on, `sort` can only have fields that are
                /// returned.
                #[builder(with = || true)]
                distinct: bool,
                /// The fields to return, in this order. With an empty list you get all of them.
                $($of_fields)*
                #[builder(into)]
                fields: $crate::model::List<$crate::model::FieldRef>,
                /// The order of the records. By default it's by `_id`. CKAN 2.10 fails if the name of a field here has
                /// a `%` in it.
                #[builder(into)]
                sort: $crate::query::sort::Sort,
                /// The most records to return, 100 by default. Sites have their own limit, usually 32000, and the
                /// answer has the one that was used.
                limit: u32,
                /// How many records to skip at the start.
                offset: u64,
                /// Counts the records on all pages. CKAN does this by default, and it takes time on a large table.
                #[switch(counting, without_total, IncludeTotal, SetIncludeTotal)]
                include_total: bool,
                /// Returns where the next page starts, for a search that's sorted by `_id` alone. Needs CKAN 2.12.
                #[since(2, 12, Refuses)]
                #[builder(with = || true)]
                include_next_page: bool,
            }
            requirement |call| {
                let reach = call.filters.as_ref().map(|filters| filters.reach());
                $crate::http::operation::datastore::datastore().and(reach.and_then($crate::http::table_filter::needed))
            };
            arguments |call, site, sent| {
                let names = $crate::http::table_filter::dollar_names(site);
                sent.with("filters", call.filters.as_ref().map(|filters| filters.written(names)))
            };
        }
    };
}

/// Adds `pages()` to `$builder`, the builder of the `datastore_search` operation `$name`, whose answer has a list of
/// `$record`.
macro_rules! search_pages {
    ($name:ident, $builder:ident, $record:ty) => {
        paged!($name, $builder, without Distinct);

        impl $crate::http::operation::Paged for $name {
            type Item = $record;

            // Records can be equal in every field but `_id`, so we let that decide between them. This goes for a search
            // for words too, because CKAN can't sort by how well a record matches together with anything else.
            fn first(mut self, site: &$crate::http::SiteProfile) -> $name {
                let by_id = $crate::query::sort::Order::ascending("_id");
                match self.sort.take() {
                    Some(sort) => self.sort = Some(sort.then(by_id)),
                    None => {
                        self.sort = Some([by_id].into());
                        self.include_next_page = $crate::http::table_filter::reads_ranges(site).then_some(true);
                    }
                }
                self
            }

            fn following(&self, page: &$crate::model::FoundRecords<Vec<$record>>, _: &$crate::http::SiteProfile) -> Option<$name> {
                let returned = u64::try_from(page.records.len()).ok().filter(|&returned| returned != 0)?;
                if page.limit.is_some_and(|limit| returned < limit) {
                    return None;
                }
                // Cloned because each page is its own call.
                let mut next = self.clone();
                // We only count the records once. Counting the ones after the start of a page would give a different
                // number.
                next.include_total = Some(false);
                match &page.next_page {
                    Some(start) => {
                        next.filters = Some($crate::query::filter::SearchFilter::from_page(next.filters.take(), start.clone()));
                        next.offset = None;
                    }
                    None => next.offset = Some(self.offset.unwrap_or(0).checked_add(returned)?),
                }
                Some(next)
            }

            fn into_items(page: $crate::model::FoundRecords<Vec<$record>>) -> Vec<$record> {
                page.records
            }
        }
    };
}
