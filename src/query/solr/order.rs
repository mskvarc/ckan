//! The order of search results.

use crate::query::solr::SolrField;
use serde::{Serialize, Serializer};
use std::fmt::{self, Display, Formatter};

/// An order by one field of the search index.
///
/// A field that's searched word by word, such as `title`, sorts by one of its words. To sort by the whole title, use
/// `title_string`.
///
/// ```
/// use ckan::query::solr::Order;
///
/// assert_eq!(
///     Order::descending("metadata_modified").to_string(),
///     "metadata_modified desc"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display)]
#[display("{field} {direction}")]
pub struct Order {
    /// The field.
    field: SolrField,
    /// Which value comes first.
    direction: Direction,
}

/// Which value comes first.
///
/// The enum is exhaustive: there are only these two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, derive_more::Display)]
pub enum Direction {
    /// The smallest value.
    #[display("asc")]
    Ascending,
    /// The largest value.
    #[display("desc")]
    Descending,
}

impl Order {
    /// Sorts by `field` in `direction`.
    #[must_use]
    pub fn new(field: impl Into<SolrField>, direction: Direction) -> Order {
        Order {
            field: field.into(),
            direction,
        }
    }

    /// Sorts by `field`, smallest value first.
    #[must_use]
    pub fn ascending(field: impl Into<SolrField>) -> Order {
        Order::new(field, Direction::Ascending)
    }

    /// Sorts by `field`, largest value first.
    #[must_use]
    pub fn descending(field: impl Into<SolrField>) -> Order {
        Order::new(field, Direction::Descending)
    }
}

/// The order of search results: by one field, then by the next.
///
/// You can make it from anything you can iterate over that holds orders.
///
/// ```
/// use ckan::query::solr::{Order, Sort};
///
/// let sort = Sort::from([Order::descending("score"), Order::ascending("title_string")]);
/// assert_eq!(sort.to_string(), "score desc, title_string asc");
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

// No derive can write the text of a list.
impl Serialize for Sort {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}
