//! Filters the way CKAN reads them.

use crate::query::filter::{
    Value,
    condition::{Bound, Comparison, Condition},
};
use jstrict::{Object, Str, Value as Json};
use std::slice;

/// The member for conditions that all have to match.
pub(super) const ALL: &str = "$and";
/// The member for conditions of which one has to match.
pub(super) const ANY: &str = "$or";
/// The number CKAN gives each record.
pub(super) const ID: &str = "_id";

/// How a site reads a field name that starts with `$`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DollarNames {
    /// CKAN 2.12: with another `$` in front, because a name with a single one is an operator.
    Doubled,
    /// An older site: as it is.
    #[cfg(any(feature = "http", test))]
    Plain,
}

/// The condition as an object, which is never empty.
pub(super) fn object(condition: &Condition, names: DollarNames) -> Object {
    let parts = match condition {
        Condition::All(parts) => parts.as_slice(),
        Condition::Nothing | Condition::Field(..) | Condition::Any(_) => slice::from_ref(condition),
    };
    let mut object = Object::new();
    let mut rest = Vec::new();
    for part in parts {
        let (name, value) = member(part, names);
        if let Some(value) = added(&mut object, &name, value) {
            rest.push(alone(name, value));
        }
    }
    if !rest.is_empty() {
        object.push(ALL, rest);
    }
    object
}

/// An object with one member.
pub(super) fn alone(name: impl Into<Str>, value: Json) -> Json {
    Json::Object(Object::from([(name, value)]))
}

/// Adds a member to the object, or hands its value back if the object already has that name. Two sides of a range become
/// one member.
fn added(object: &mut Object, name: &Str, value: Json) -> Option<Json> {
    match (object.get_last_mut(name), value) {
        (None, value) => {
            object.push(name, value);
            None
        }
        (Some(Json::Object(range)), Json::Object(other)) if !other.keys().any(|side| range.contains_key(side)) => {
            for (side, value) in other {
                range.push(side, value);
            }
            None
        }
        (Some(_), value) => Some(value),
    }
}

/// The member that a condition is written as.
fn member(condition: &Condition, names: DollarNames) -> (Str, Json) {
    let joined = |parts: &[Condition]| Json::Array(parts.iter().map(|part| Json::Object(object(part, names))).collect());
    match condition {
        // No value in a database equals `null`, so this finds nothing on any release.
        Condition::Nothing => (ID.into(), Json::Null),
        Condition::Field(field, comparison) => {
            let escape = if names == DollarNames::Doubled && field.as_str().starts_with('$') {
                "$"
            } else {
                ""
            };
            (format!("{escape}{field}").into(), compared(comparison))
        }
        Condition::All(parts) => (ALL.into(), joined(parts)),
        Condition::Any(parts) => (ANY.into(), joined(parts)),
    }
}

/// What goes after the field's name.
fn compared(comparison: &Comparison) -> Json {
    match comparison {
        Comparison::Is(value) => value.json(),
        Comparison::AnyOf(values) => Json::Array(values.iter().map(Value::json).collect()),
        Comparison::Within(bound, value) => range(*bound, value),
    }
}

/// One side of a range.
fn range(bound: Bound, value: &Value) -> Json {
    alone(bound.to_string(), value.json())
}

#[cfg(test)]
mod tests {
    use crate::query::filter::{DollarNames, Filter, field};

    /// The filter the way CKAN 2.12 takes it, and the way an older site does.
    fn written(filter: &Filter) -> [String; 2] {
        [DollarNames::Doubled, DollarNames::Plain].map(|names| filter.written(names).to_string())
    }

    #[test]
    fn a_name_that_starts_with_a_dollar_gets_another_only_where_one_is_an_operator() {
        assert_eq!(written(&field("$price").is(5)), [r#"{"$$price":5}"#, r#"{"$price":5}"#]);
        assert_eq!(written(&field("$$price").is(5)), [r#"{"$$$price":5}"#, r#"{"$$price":5}"#]);
        assert_eq!(written(&field("$or").is(5)), [r#"{"$$or":5}"#, r#"{"$or":5}"#]);
        assert_eq!(written(&field("a$b").is(5)), [r#"{"a$b":5}"#, r#"{"a$b":5}"#]);
        let nested = field("$a").is(1) | field("$a").gt(5);
        assert_eq!(written(&nested)[0], r#"{"$or":[{"$$a":1},{"$$a":{"gt":5}}]}"#);
    }

    #[test]
    fn conditions_that_do_not_fit_into_one_object_are_joined_by_an_operator() {
        let count = || field("count");
        let either = || field("a").is(1) | field("b").is(2);
        for (filter, expected) in [
            (count().gte(2) & count().lt(4), r#"{"count":{"gte":2,"lt":4}}"#),
            (count().gte(2) & count().gte(4), r#"{"count":{"gte":2},"$and":[{"count":{"gte":4}}]}"#),
            (count().is(2) & count().is(4), r#"{"count":2,"$and":[{"count":4}]}"#),
            (count().is(2) & count().lt(4), r#"{"count":2,"$and":[{"count":{"lt":4}}]}"#),
            (either() & count().is(2), r#"{"$or":[{"a":1},{"b":2}],"count":2}"#),
            (either() & either(), r#"{"$or":[{"a":1},{"b":2}],"$and":[{"$or":[{"a":1},{"b":2}]}]}"#),
            (
                (field("a").is(1) & field("b").is(2)) | count().is(3) | either(),
                r#"{"$or":[{"a":1,"b":2},{"count":3},{"a":1},{"b":2}]}"#,
            ),
        ] {
            assert_eq!(filter.to_string(), expected);
        }
    }

    #[test]
    fn a_filter_is_never_an_empty_object_and_never_has_an_empty_list() {
        let none: [&str; 0] = [];
        let nothing = || field("a").any_of(none);
        let only = field("b").is(1);
        for filter in [
            nothing(),
            Filter::any_of([]),
            Filter::any_of([nothing(), nothing()]),
            nothing() & only.clone(),
            only.clone() & nothing(),
            nothing() & nothing(),
            nothing() | nothing(),
            (nothing() | nothing()) & (only.clone() | only.clone()),
        ] {
            assert_eq!(written(&filter), [r#"{"_id":null}"#, r#"{"_id":null}"#]);
        }
        for filter in [nothing() | only.clone(), only.clone() | nothing(), Filter::any_of([only.clone(), nothing()])] {
            assert_eq!(filter, only);
        }
    }
}
