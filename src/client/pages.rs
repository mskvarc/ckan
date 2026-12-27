//! Walking through the pages of a list.

use crate::{
    client::{Answering, Client, ClientError, ResultOnly, Transport},
    http::{
        Answered,
        operation::{Operation, Paged, SeenItems},
    },
    seal::Seal,
};
use futures_core::Stream;
use std::{
    pin::Pin,
    task::{Context, Poll, ready},
};

/// A walk through the pages of a list, from a builder's `pages()`.
///
/// The next page starts after what the site returned, not after what you asked for. If you ask for more than the site's
/// limit, it returns fewer items and doesn't tell you.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     query::solr::field,
/// };
///
/// async fn names<T: Transport>(client: &Client<T>) -> Result<Vec<String>> {
///     let mut names = Vec::new();
///     let mut pages = client
///         .datasets()
///         .search()
///         .q(field("tags").is("air"))
///         .rows(500)
///         .pages();
///     while let Some(page) = pages.next().await {
///         names.extend(
///             page?
///                 .results
///                 .into_iter()
///                 .map(|dataset| dataset.name.to_string()),
///         );
///     }
///     Ok(names)
/// }
/// ```
///
/// [`try_collect`](Self::try_collect) returns the items of all pages at once, and [`into_stream`](Self::into_stream)
/// turns the walk into a [`Stream`] for code that takes one.
///
/// # A list that changes during the walk
///
/// You get every item once, even if others turn up before it in the meantime: the items of an earlier page are left out
/// of a later one, which can then be shorter or empty. There are two exceptions:
///
/// - When an item is removed from an earlier page, the later ones move forward, so you can miss one of them.
/// - The client can't recognise a table's record when it comes round again. If you set your own order, you can get one
///   twice when others turn up before it.
///
/// # Giving up on a page
///
/// If you drop the future of [`next`](Self::next) before it's done, as `tokio::time::timeout` does, the walk stays
/// where it is and the next call asks for the same page again.
#[derive(Debug, Clone)]
pub struct Pages<'c, T, O, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
    /// The call for the next page, or `None` when there are no pages left.
    next: Option<O>,
    /// The items of the pages so far.
    seen: SeenItems,
}

impl<'c, T: Transport, O: Paged, M: Answering> Pages<'c, T, O, M> {
    /// Starts a walk through the list that `operation` returns.
    pub(super) fn new(client: &'c Client<T, M>, operation: O) -> Pages<'c, T, O, M> {
        Pages {
            client,
            next: Some(operation.first(client.endpoint().profile())),
            seen: SeenItems::default(),
        }
    }
}

impl<T: Transport, O: Paged + Send + Sync, M: Answering> Pages<'_, T, O, M> {
    /// Returns the next page, or `None` after the last one or after an error.
    ///
    /// # Errors
    ///
    /// Yields [`ClientError`] when the call for the page fails.
    pub async fn next(&mut self) -> Option<Result<M::Answer<O::Output>, ClientError<T::Error>>> {
        let answered = self.answered().await?;
        Some(answered.map(|answered| M::answer(Seal::new(), answered)))
    }

    /// Returns the items of all pages, in order.
    ///
    /// # Errors
    ///
    /// Returns the first [`ClientError`], in which case the items of earlier pages are lost.
    pub async fn try_collect(mut self) -> Result<Vec<O::Item>, ClientError<T::Error>>
    where
        O::Item: Send,
    {
        let mut items = Vec::new();
        while let Some(page) = self.answered().await {
            items.extend(O::into_items(page?.result));
        }
        Ok(items)
    }

    /// Returns the next page with what came with it. The walk only moves on once the answer is there.
    async fn answered(&mut self) -> Option<Result<Answered<O::Output>, ClientError<T::Error>>> {
        let operation = self.next.as_ref()?;
        let answered = self.client.answered(operation).await;
        let following = answered
            .as_ref()
            .ok()
            .and_then(|page| operation.following(&page.result, self.client.endpoint().profile()));
        self.next = following;
        Some(answered.map(|page| Answered {
            result: O::without_seen(page.result, &mut self.seen),
            ..page
        }))
    }
}

impl<'c, T: Transport, O: Paged + Send + Sync + 'c, M: Answering> Pages<'c, T, O, M> {
    /// Turns the walk into a [`Stream`] of its pages, for code that takes one.
    ///
    /// ```
    /// use anyhow::Result;
    /// use ckan::client::{Client, Transport};
    /// use futures_util::TryStreamExt;
    ///
    /// async fn names<T: Transport>(client: &Client<T>) -> Result<Vec<String>> {
    ///     let pages = client.datasets().search().rows(500).pages().into_stream();
    ///     let names = pages.map_ok(|page| {
    ///         let datasets = page.results.into_iter();
    ///         datasets
    ///             .map(|dataset| dataset.name.to_string())
    ///             .collect::<Vec<_>>()
    ///     });
    ///     Ok(names.try_concat().await?)
    /// }
    /// ```
    ///
    /// The stream ends after the last page or after an error, as [`next`](Self::next) does. It sends the call for a
    /// page only when it's asked for one, and if you drop the stream while it's waiting, it gives up on the call.
    pub fn into_stream(self) -> impl Stream<Item = Result<M::Answer<O::Output>, ClientError<T::Error>>> + Send + Unpin {
        PageStream { next: Some(next_page(self)) }
    }
}

/// A page of a walk, or why the call for it failed.
type Page<T, O, M> = Result<<M as Answering>::Answer<<O as Operation>::Output>, ClientError<<T as Transport>::Error>>;

/// The call for the next page of a walk, which hands the walk back along with the page.
type NextPage<'c, T, O, M> = Pin<Box<dyn Future<Output = (Pages<'c, T, O, M>, Option<Page<T, O, M>>)> + Send + 'c>>;

/// A walk through the pages of a list as a [`Stream`], from [`Pages::into_stream`].
struct PageStream<'c, T: Transport, O: Paged, M: Answering> {
    /// The call for the next page, or `None` once the walk has ended.
    next: Option<NextPage<'c, T, O, M>>,
}

/// Asks for the next page of a walk, and hands the walk back along with the page.
fn next_page<'c, T: Transport, O: Paged + Send + Sync + 'c, M: Answering>(mut pages: Pages<'c, T, O, M>) -> NextPage<'c, T, O, M> {
    Box::pin(async move {
        let page = pages.next().await;
        (pages, page)
    })
}

impl<'c, T: Transport, O: Paged + Send + Sync + 'c, M: Answering> Stream for PageStream<'c, T, O, M> {
    type Item = Page<T, O, M>;

    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Page<T, O, M>>> {
        let Some(next) = self.next.as_mut() else {
            return Poll::Ready(None);
        };
        let (pages, page) = ready!(next.as_mut().poll(context));
        self.next = page.is_some().then(|| next_page(pages));
        Poll::Ready(page)
    }
}
