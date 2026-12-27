//! Filters in calls to a site that may not understand all of them.

use crate::{
    model::{NextPage, RawJson},
    query::filter::{
        DollarNames,
        Filter,
        SearchFilter,
        written::{ALL, ANY, ID, alone, object},
    },
};
use jstrict::{Object, Value as Json};

/// What an older site makes of a filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reach {
    /// Every release understands it.
    Everywhere,
    /// An older site takes the operator in it for a field that doesn't exist, and says so.
    Refused,
    /// An older site compares the field with an object, then fails or finds nothing.
    Misread,
}

impl Reach {
    /// What an older site makes of the filter `object`. Such a site checks all the field names before it compares any
    /// of the fields.
    fn of(object: &Object) -> Reach {
        if object.keys().any(|name| [ALL, ANY].contains(&name)) {
            Reach::Refused
        } else if object.values().any(|value| value.as_object().is_some()) {
            Reach::Misread
        } else {
            Reach::Everywhere
        }
    }
}

impl Filter {
    /// What an older site makes of the filter.
    pub(crate) fn reach(&self) -> Reach {
        Reach::of(&object(&self.0, DollarNames::Doubled))
    }

    /// The filter of a dump, written for a site that reads field names as `names` says.
    ///
    /// For a dump, CKAN 2.12 reads the table page by page, and replaces a condition on the record number with the start
    /// of each page. The dump would then run on to the end of the table, so for 2.12 that condition goes inside another
    /// one.
    pub(crate) fn written_for_dump(&self, names: DollarNames) -> RawJson {
        let object = object(&self.0, names);
        RawJson::from_json(Json::Object(match names {
            DollarNames::Doubled => with_id_inside(object),
            DollarNames::Plain => object,
        }))
    }
}

impl SearchFilter {
    /// The same search starting from `page`, which replaces any earlier page. Without a search, it's only the page.
    pub(crate) fn from_page(search: Option<SearchFilter>, page: NextPage) -> SearchFilter {
        SearchFilter {
            filters: search.and_then(|search| search.filters),
            page: Some(page),
        }
    }

    /// What an older site makes of the filter.
    pub(crate) fn reach(&self) -> Reach {
        match (self.filters.as_deref(), &self.page) {
            (Some([_, _, ..]), None) => Reach::Misread,
            _ => self.joined().reach(),
        }
    }
}

/// The same filter, with the condition on the record number moved in among those of `$and`.
fn with_id_inside(mut object: Object) -> Object {
    let Some(on_id) = object.remove_all(ID) else {
        return object;
    };
    let mut all = vec![alone(ID, on_id)];
    if let Some(Json::Array(others)) = object.remove_all(ALL) {
        all.extend(others);
    }
    object.push(ALL, all);
    object
}

#[cfg(test)]
mod tests {
    use crate::query::filter::{DollarNames, Filter, Reach, field};

    #[test]
    fn an_older_site_reads_only_comparisons_of_different_fields_with_values() {
        let count = || field("count");
        for (filter, reach) in [
            (count().is(1), Reach::Everywhere),
            (count().any_of([1, 2]) & field("a").is("b"), Reach::Everywhere),
            (count().any_of([1; 0]), Reach::Everywhere),
            (count().gt(1), Reach::Misread),
            (count().gte(1) & count().lt(4) & field("a").is("b"), Reach::Misread),
            (count().is(1) | count().is(2), Reach::Refused),
            (count().is(1) & count().is(2), Reach::Refused),
            ((count().gt(1) | count().is(0)) & field("a").lt(3), Reach::Refused),
        ] {
            assert_eq!(filter.reach(), reach, "{filter}");
        }
    }

    #[test]
    fn a_dump_gets_the_condition_on_the_number_of_a_record_inside_another() {
        for (filter, expected) in [
            (field("a").is(1), r#"{"a":1}"#),
            (field("_id").is(5), r#"{"$and":[{"_id":5}]}"#),
            (field("_id").lte(5) & field("a").is(1), r#"{"a":1,"$and":[{"_id":{"lte":5}}]}"#),
            (field("_id").is(5) & field("_id").is(6), r#"{"$and":[{"_id":5},{"_id":6}]}"#),
            (field("_id").is(5) | field("_id").is(6), r#"{"$or":[{"_id":5},{"_id":6}]}"#),
            (Filter::any_of([]), r#"{"$and":[{"_id":null}]}"#),
        ] {
            assert_eq!(filter.written_for_dump(DollarNames::Doubled).to_string(), expected);
        }
        let on_older = field("_id").is(5).written_for_dump(DollarNames::Plain);
        assert_eq!(on_older.to_string(), r#"{"_id":5}"#);
    }
}
