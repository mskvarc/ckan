//! Downloading a file.

use crate::{
    client::{Answering, Client, ClientError, ResultOnly, StreamingTransport, Transport},
    http::{
        download::Download,
        response::{no_file, typed_header},
    },
};
use bytes::{Bytes, BytesMut};
use futures_core::Stream;
use http::{Response, header::CONTENT_TYPE, response::Parts};
use http_body::{Body, Frame};
use mediatype::MediaTypeBuf;
use std::{
    future::poll_fn,
    pin::Pin,
    task::{Context, Poll, ready},
};

/// How many bytes to keep of an answer that isn't the file.
const LONGEST_PAGE: usize = 65_536;

/// A download that's ready to send, from [`Client::download`] or one of the handles.
///
/// It ends with [`send`](Self::send), which returns the whole file, or [`stream`](Self::stream), which returns it piece
/// by piece.
///
/// A site can keep its files in separate storage, or only have a link to a file, and then it redirects there. The
/// client follows, but sends the other host neither your token nor any header you set for the site.
#[derive(Debug, Clone, Copy)]
pub struct Downloading<'c, T, D, M = ResultOnly> {
    /// The client that sends the request.
    client: &'c Client<T, M>,
    /// The file.
    download: D,
}

/// A downloaded file.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Downloaded {
    /// The content of the file.
    pub content: Bytes,
    /// The head of the response. If the site redirects to another host, it's that host's response.
    pub head: Parts,
}

/// A file that's being downloaded.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, StreamingTransport};
///
/// async fn size<T: StreamingTransport>(client: &Client<T>) -> Result<usize> {
///     let mut file = client
///         .resources()
///         .download("air-quality-2025", "a1b2")
///         .stream()
///         .await?;
///     let mut size = 0;
///     while let Some(piece) = file.next().await {
///         size += piece?.len();
///     }
///     Ok(size)
/// }
/// ```
///
/// It's also a [`Stream`] of its pieces, for code that takes one:
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, StreamingTransport};
/// use futures_util::TryStreamExt;
/// use std::io::Error;
/// use tokio::io::{AsyncWrite, copy};
/// use tokio_util::io::StreamReader;
///
/// /// Writes the file to `target` and returns how many bytes it has.
/// async fn save<T, W>(client: &Client<T>, target: &mut W) -> Result<u64>
/// where
///     T: StreamingTransport,
///     W: AsyncWrite + Unpin,
/// {
///     let download = client.resources().download("air-quality-2025", "a1b2");
///     let file = download.stream().await?.map_err(Error::other);
///     Ok(copy(&mut StreamReader::new(file), target).await?)
/// }
/// ```
#[derive(derive_more::Debug)]
#[non_exhaustive]
pub struct DownloadStream<B> {
    /// The head of the response. If the site redirects to another host, it's that host's response.
    pub head: Parts,
    /// The rest of the file.
    #[debug("..")]
    body: Pin<Box<B>>,
}

impl<'c, T: Transport, D: Download, M: Answering> Downloading<'c, T, D, M> {
    /// Prepares to download `download` with `client`.
    pub(super) const fn new(client: &'c Client<T, M>, download: D) -> Downloading<'c, T, D, M> {
        Downloading { client, download }
    }

    /// Downloads the file and returns it whole.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] when the request isn't sent, when no response arrives, or when the response isn't the
    /// file. The last one is [`ResponseError::NoFile`](crate::http::ResponseError::NoFile).
    pub async fn send(self) -> Result<Downloaded, ClientError<T::Error>> {
        let request = self.client.endpoint().download_request(&self.download)?;
        let response = self.client.exchange(request).await.map_err(ClientError::Transport)?;
        if !response.status().is_success() {
            return Err(ClientError::Response(no_file(response)));
        }
        let (head, content) = response.into_parts();
        Ok(Downloaded { content, head })
    }
}

impl<T: StreamingTransport, D: Download, M: Answering> Downloading<'_, T, D, M> {
    /// Starts downloading the file, and returns it as soon as the site starts sending it.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] when [`send`](Self::send) would.
    pub async fn stream(self) -> Result<DownloadStream<T::Body>, ClientError<T::Error>> {
        let request = self.client.endpoint().download_request(&self.download)?;
        let response = self.client.streaming_exchange(request).await.map_err(ClientError::Transport)?;
        let is_file = response.status().is_success();
        let file = DownloadStream::new(response);
        if is_file {
            return Ok(file);
        }
        let page = file.gathered(LONGEST_PAGE).await.map_err(ClientError::Transport)?;
        Err(ClientError::Response(no_file(page)))
    }
}

impl Downloaded {
    /// The file's media type, according to the response.
    #[must_use]
    pub fn media_type(&self) -> Option<MediaTypeBuf> {
        typed_header(&self.head.headers, &CONTENT_TYPE)
    }
}

impl<B: Body<Data = Bytes>> DownloadStream<B> {
    /// Streams the body of a response.
    pub(super) fn new(response: Response<B>) -> DownloadStream<B> {
        let (head, body) = response.into_parts();
        DownloadStream { head, body: Box::pin(body) }
    }

    /// The file's media type, according to the response.
    #[must_use]
    pub fn media_type(&self) -> Option<MediaTypeBuf> {
        typed_header(&self.head.headers, &CONTENT_TYPE)
    }

    /// How many bytes are still to come, if the site tells you.
    #[must_use]
    pub fn remaining(&self) -> Option<u64> {
        self.body.size_hint().exact()
    }

    /// Returns the next piece of the file, or `None` at the end.
    ///
    /// # Errors
    ///
    /// Yields the transport's error when the file doesn't arrive in full.
    pub async fn next(&mut self) -> Option<Result<Bytes, B::Error>> {
        poll_fn(|context| Pin::new(&mut *self).poll_next(context)).await
    }

    /// Reads the body into memory, cut off after `most` bytes, and returns the response with it.
    pub(super) async fn gathered(mut self, most: usize) -> Result<Response<Bytes>, B::Error> {
        let mut content = BytesMut::new();
        while content.len() < most
            && let Some(piece) = self.next().await
        {
            content.extend_from_slice(&piece?);
        }
        content.truncate(most);
        Ok(Response::from_parts(self.head, content.freeze()))
    }
}

impl<B: Body<Data = Bytes>> Stream for DownloadStream<B> {
    type Item = Result<Bytes, B::Error>;

    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Result<Bytes, B::Error>>> {
        loop {
            match ready!(self.body.as_mut().poll_frame(context)).map(|frame| frame.map(Frame::into_data)) {
                Some(Ok(Ok(piece))) => return Poll::Ready(Some(Ok(piece))),
                // Headers that come after the body aren't part of the file.
                Some(Ok(Err(_))) => {}
                Some(Err(error)) => return Poll::Ready(Some(Err(error))),
                None => return Poll::Ready(None),
            }
        }
    }
}
