//! What a walk through the pages of a list has returned so far.

use std::collections::HashSet;

/// The items a walk through the pages of a list has returned so far, each by the key that tells it from the rest.
///
/// The next page starts after a number of items. If an item comes to the front of the list during the walk, it moves
/// the others back, and the next page has some of them again. [`Paged::without_seen`](crate::http::operation::Paged)
/// leaves those out.
///
/// ```
/// use ckan::http::operation::SeenItems;
///
/// let mut seen = SeenItems::default();
/// let mut names = |page: Vec<&'static str>| -> Vec<&'static str> {
///     page.into_iter().filter(|name| seen.is_new(name)).collect()
/// };
/// assert_eq!(names(vec!["air", "soil"]), ["air", "soil"]);
/// assert_eq!(names(vec!["soil", "water"]), ["water"]);
/// ```
#[derive(Debug, Clone, Default)]
pub struct SeenItems(HashSet<String>);

impl SeenItems {
    /// Returns whether the item with this key is new. From then on it counts as seen.
    pub fn is_new(&mut self, key: &str) -> bool {
        !self.0.contains(key) && self.0.insert(key.to_owned())
    }
}
