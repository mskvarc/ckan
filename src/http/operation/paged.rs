//! Operations that return a list page by page.

use crate::http::{
    SiteProfile,
    operation::{Operation, SeenItems},
};

/// An operation that returns one page of a longer list.
///
/// [`Pages`](crate::client::Pages) sends it again and again until the list is complete. You can implement it for a
/// plugin's action.
///
/// A site can return fewer items than you asked for, because it has its own limit and doesn't say so. That's why the
/// next page starts after the items that were returned, not after the ones that were asked for.
///
/// Any method added to the trait later will have a default, so your implementation keeps compiling.
pub trait Paged: Operation + Sized {
    /// An item of the list.
    type Item;

    /// The call for the first page.
    ///
    /// The items need an order in which no two are equal, or one can be on two pages and another on none. If an
    /// operation doesn't have such an order by itself, add it here.
    #[must_use]
    fn first(self, _site: &SiteProfile) -> Self {
        self
    }

    /// The call for the page after `page`, or `None` when `page` is the last one. `page` is what this call returned.
    fn following(&self, page: &Self::Output, site: &SiteProfile) -> Option<Self>;

    /// The page without the items an earlier page already had. They come up again when others got in front of them in
    /// the meantime.
    ///
    /// By default the page is returned as it is, so an item can be on two pages. If an operation's items have an id,
    /// leave the repeats out here.
    #[must_use]
    fn without_seen(page: Self::Output, _seen: &mut SeenItems) -> Self::Output {
        page
    }

    /// The items of a page.
    fn into_items(page: Self::Output) -> Vec<Self::Item>;
}
