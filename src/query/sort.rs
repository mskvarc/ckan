//! The order of a table's records.
//!
//! `datastore_search` takes a [`Sort`], which has an [`Order`] for each field.
//!
//! ```
//! use ckan::query::sort::{Order, Sort};
//!
//! let sort = Sort::from([
//!     Order::descending("NO2 (µg/m³)").nulls_last(),
//!     Order::ascending("station"),
//! ]);
//! assert_eq!(
//!     sort.to_string(),
//!     r#""NO2 (µg/m³)" desc nulls last, "station" asc"#
//! );
//! ```
//!
//! # Orders
//!
//! [`Sort`], [`Order`].

use crate::model::FieldRef;
use serde::{Serialize, Serializer};
use std::fmt::{self, Display, Formatter};

/// An order by one field of a table.
///
/// By default, an empty field comes last when you sort by the smallest value first, and first when you sort by the
/// largest.
///
/// ```
/// use ckan::query::sort::Order;
///
/// assert_eq!(
///     Order::ascending("measured").nulls_first().to_string(),
///     r#""measured" asc nulls first"#
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Order {
    /// The field.
    field: FieldRef,
    /// Which value comes first.
    direction: Direction,
    /// Where records without a value go.
    nulls: Option<Nulls>,
}

/// Which value comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    /// The smallest value.
    Ascending,
    /// The largest value.
    Descending,
}

/// Where records without a value go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Nulls {
    /// Before all others.
    First,
    /// After all others.
    Last,
}

impl Order {
    /// Sorts by `field`, smallest value first.
    #[must_use]
    pub fn ascending(field: impl Into<FieldRef>) -> Order {
        Order::new(field.into(), Direction::Ascending)
    }

    /// Sorts by `field`, largest value first.
    #[must_use]
    pub fn descending(field: impl Into<FieldRef>) -> Order {
        Order::new(field.into(), Direction::Descending)
    }

    /// The same order, but records without a value come first.
    #[must_use]
    pub fn nulls_first(self) -> Order {
        Order {
            nulls: Some(Nulls::First),
            ..self
        }
    }

    /// The same order, but records without a value come last.
    #[must_use]
    pub fn nulls_last(self) -> Order {
        Order {
            nulls: Some(Nulls::Last),
            ..self
        }
    }

    /// Sorts by `field` in `direction`.
    const fn new(field: FieldRef, direction: Direction) -> Order {
        Order { field, direction, nulls: None }
    }
}

// No derive can leave out what isn't set. The name goes in quotation marks, because CKAN would otherwise read the end
// of a name such as `measured desc` as the direction. The name itself can't have any in it.
impl Display for Order {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let direction = match self.direction {
            Direction::Ascending => "asc",
            Direction::Descending => "desc",
        };
        let nulls = match self.nulls {
            None => "",
            Some(Nulls::First) => " nulls first",
            Some(Nulls::Last) => " nulls last",
        };
        write!(formatter, r#""{}" {direction}{nulls}"#, self.field)
    }
}

/// The order of a table's records: by one field, then by the next.
///
/// You can make it from anything you can iterate over that holds orders. With an empty list, the records are sorted by
/// `_id`, or by how well they match the text you search for.
///
/// ```
/// use ckan::query::sort::{Order, Sort};
///
/// let sort = Sort::from([Order::ascending("station"), Order::descending("measured")]);
/// assert_eq!(sort.to_string(), r#""station" asc, "measured" desc"#);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Sort(Vec<Order>);

impl Sort {
    /// The same order, with `last` to break the remaining ties.
    #[must_use]
    pub fn then(mut self, last: Order) -> Sort {
        self.0.push(last);
        self
    }
}

// No derive can convert everything that holds orders.
impl<I: IntoIterator<Item = Order>> From<I> for Sort {
    fn from(orders: I) -> Sort {
        Sort(orders.into_iter().collect())
    }
}

// No derive can join a list.
impl Display for Sort {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.iter().enumerate().try_for_each(|(index, order)| {
            let separator = if index == 0 { "" } else { ", " };
            write!(formatter, "{separator}{order}")
        })
    }
}

// No derive can write a list of texts. If we sent a single text, CKAN would split it at every comma, even one inside a
// field name.
impl Serialize for Sort {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter().map(Order::to_string))
    }
}

#[cfg(test)]
mod tests {
    use crate::query::sort::{Order, Sort};

    #[test]
    fn a_name_with_a_comma_or_a_direction_stays_one_field() {
        let sort = Sort::from([Order::ascending("a,b"), Order::descending("x desc")]).then(Order::ascending("_id"));
        assert_eq!(serde_json::to_string(&sort).unwrap(), r#"["\"a,b\" asc","\"x desc\" desc","\"_id\" asc"]"#);
    }
}
