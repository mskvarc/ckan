//! Comparisons of one field.

use crate::{
    model::FieldRef,
    query::filter::{
        Filter,
        Value,
        condition::{Bound, Comparison},
    },
};

/// A field to compare with values, from [`field`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldFilter(FieldRef);

/// Starts a comparison of the field `name`.
///
/// ```
/// use ckan::query::filter::field;
///
/// assert_eq!(
///     field("station").is("East").to_string(),
///     r#"{"station":"East"}"#
/// );
/// assert_eq!(
///     (field("year").gte(2020) & field("year").lt(2025)).to_string(),
///     r#"{"year":{"gte":2020,"lt":2025}}"#
/// );
/// ```
///
/// You can give any name as it is, even one that starts with `$`.
#[must_use]
pub fn field(name: impl Into<FieldRef>) -> FieldFilter {
    FieldFilter(name.into())
}

impl FieldFilter {
    /// The field has this value.
    #[must_use]
    pub fn is(self, value: impl Into<Value>) -> Filter {
        self.compared(Comparison::Is(value.into()))
    }

    /// The field has one of these values. With an empty list, no record matches.
    ///
    /// Don't use it on a field that holds a list, because older and later sites read the values differently there.
    /// [`Value::array`] makes a value for such a field.
    #[must_use]
    pub fn any_of(self, values: impl IntoIterator<Item = impl Into<Value>>) -> Filter {
        let values: Vec<Value> = values.into_iter().map(Into::into).collect();
        if values.is_empty() {
            Filter::nothing()
        } else {
            self.compared(Comparison::AnyOf(values))
        }
    }

    /// The field has a larger value. Needs CKAN 2.12.
    #[must_use]
    pub fn gt(self, value: impl Into<Value>) -> Filter {
        self.compared(Comparison::Within(Bound::Gt, value.into()))
    }

    /// The field has this value or a larger one. Needs CKAN 2.12.
    #[must_use]
    pub fn gte(self, value: impl Into<Value>) -> Filter {
        self.compared(Comparison::Within(Bound::Gte, value.into()))
    }

    /// The field has a smaller value. Needs CKAN 2.12.
    #[must_use]
    pub fn lt(self, value: impl Into<Value>) -> Filter {
        self.compared(Comparison::Within(Bound::Lt, value.into()))
    }

    /// The field has this value or a smaller one. Needs CKAN 2.12.
    #[must_use]
    pub fn lte(self, value: impl Into<Value>) -> Filter {
        self.compared(Comparison::Within(Bound::Lte, value.into()))
    }

    /// A filter with one comparison of the field.
    fn compared(self, comparison: Comparison) -> Filter {
        Filter::comparing(self.0, comparison)
    }
}
