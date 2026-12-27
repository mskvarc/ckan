//! The conditions of a filter.

use crate::{
    model::{FieldRef, NextPage, RawJson, next_page::PageStart},
    query::filter::{DollarNames, Value, field, written::object},
};
use jstrict::Value as Json;
use serde::{Serialize, Serializer};
use std::{
    fmt::{self, Display, Formatter},
    ops::{BitAnd, BitOr},
};

/// The records of a table that match a condition.
///
/// It always has a condition, so a call that deletes what it matches can't turn into one that deletes everything. See
/// the [module](crate::query::filter) for how to make one.
///
/// ```
/// use ckan::query::filter::field;
///
/// let old = field("measured").lt("2020-01-01") & field("station").is("East");
/// assert_eq!(
///     old.to_string(),
///     r#"{"measured":{"lt":"2020-01-01"},"station":"East"}"#
/// );
/// ```
///
/// It prints as the JSON that CKAN 2.12 takes. In a call to an older site, a field name that starts with `$` is written
/// the way that site reads it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Filter(pub(super) Condition);

/// A condition on a record.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum Condition {
    /// No record matches. This is never part of another condition.
    Nothing,
    /// A field compared with one value or several.
    Field(FieldRef, Comparison),
    /// All of these conditions. There are at least two, and none of them is itself `All` or `Nothing`.
    All(Vec<Condition>),
    /// One or more of these conditions. There are at least two, and none of them is itself `Any` or `Nothing`.
    Any(Vec<Condition>),
}

/// A comparison of a field.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum Comparison {
    /// The field has this value.
    Is(Value),
    /// The field has one of these values. There's at least one.
    AnyOf(Vec<Value>),
    /// The field's value is on this side of the given value.
    Within(Bound, Value),
}

/// A side of a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, derive_more::Display)]
pub(super) enum Bound {
    /// Above it.
    #[display("gt")]
    Gt,
    /// Above it, or equal to it.
    #[display("gte")]
    Gte,
    /// Below it.
    #[display("lt")]
    Lt,
    /// Below it, or equal to it.
    #[display("lte")]
    Lte,
}

impl Filter {
    /// The records that match at least one of `filters`. With an empty list, no record matches. More than one filter
    /// needs CKAN 2.12.
    ///
    /// ```
    /// use ckan::query::filter::{Filter, field};
    ///
    /// let years = [2020, 2025].map(|year| field("year").is(year) & field("month").is(1));
    /// assert_eq!(
    ///     Filter::any_of(years).to_string(),
    ///     r#"{"$or":[{"year":2020,"month":1},{"year":2025,"month":1}]}"#
    /// );
    /// assert_eq!(Filter::any_of([]).to_string(), r#"{"_id":null}"#);
    /// ```
    #[must_use]
    pub fn any_of(filters: impl IntoIterator<Item = Filter>) -> Filter {
        filters.into_iter().fold(Filter::nothing(), BitOr::bitor)
    }

    /// A filter that no record matches.
    pub(super) const fn nothing() -> Filter {
        Filter(Condition::Nothing)
    }

    /// A filter with one comparison of `field`.
    pub(super) const fn comparing(field: FieldRef, comparison: Comparison) -> Filter {
        Filter(Condition::Field(field, comparison))
    }

    /// The filter, written for a site that reads field names as `names` says.
    pub(crate) fn written(&self, names: DollarNames) -> RawJson {
        RawJson::from_json(Json::Object(object(&self.0, names)))
    }
}

// No derive can join two conditions into one.
impl BitAnd for Filter {
    type Output = Filter;

    fn bitand(self, other: Filter) -> Filter {
        Filter(match (self.0, other.0) {
            (Condition::Nothing, _) | (_, Condition::Nothing) => Condition::Nothing,
            (Condition::All(mut first), Condition::All(second)) => {
                first.extend(second);
                Condition::All(first)
            }
            (Condition::All(mut first), second) => {
                first.push(second);
                Condition::All(first)
            }
            (first, Condition::All(mut second)) => {
                second.insert(0, first);
                Condition::All(second)
            }
            (first, second) => Condition::All(vec![first, second]),
        })
    }
}

// No derive can join two conditions into one.
impl BitOr for Filter {
    type Output = Filter;

    fn bitor(self, other: Filter) -> Filter {
        Filter(match (self.0, other.0) {
            (Condition::Nothing, only) | (only, Condition::Nothing) => only,
            (Condition::Any(mut first), Condition::Any(second)) => {
                first.extend(second);
                Condition::Any(first)
            }
            (Condition::Any(mut first), second) => {
                first.push(second);
                Condition::Any(first)
            }
            (first, Condition::Any(mut second)) => {
                second.insert(0, first);
                Condition::Any(second)
            }
            (first, second) => Condition::Any(vec![first, second]),
        })
    }
}

// No derive can turn the start of a page into a comparison.
impl From<NextPage> for Filter {
    fn from(next: NextPage) -> Filter {
        let id = field("_id");
        match next.id {
            PageStart::Above(last) => id.gt(Value::sent(last)),
            PageStart::Below(last) => id.lt(Value::sent(last)),
        }
    }
}

// The text is the JSON the filter is sent as, and no derive can print that.
impl Display for Filter {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.written(DollarNames::Doubled), formatter)
    }
}

// No derive can write the conditions the way CKAN reads them.
impl Serialize for Filter {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.written(DollarNames::Doubled).serialize(serializer)
    }
}
