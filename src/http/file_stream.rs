//! A file that's uploaded piece by piece.

use crate::http::upload::media_type_of;
use bytes::Bytes;
use futures_core::Stream;
use mediatype::{MediaType, MediaTypeBuf};
use std::{io, pin::Pin};
use sync_wrapper::SyncWrapper;

/// A file's content, piece by piece. Only its owner can reach the stream, so this is `Sync` whatever the stream is, and
/// HTTP libraries want that of a body.
pub(crate) type Pieces = SyncWrapper<Pin<Box<dyn Stream<Item = io::Result<Bytes>> + Send>>>;

/// A file that's uploaded piece by piece, so it's never in memory as a whole.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, StreamingTransport},
///     http::FileStream,
///     model::ResourceDraft,
/// };
/// use tokio::io::{AsyncRead, BufReader};
/// use tokio_util::io::ReaderStream;
///
/// /// Uploads what `file` reads, which is `size` bytes long.
/// async fn publish<T, R>(client: &Client<T>, file: R, size: u64) -> Result<()>
/// where
///     T: StreamingTransport,
///     R: AsyncRead + Send + 'static,
/// {
///     let table = FileStream::new(
///         "readings.csv",
///         size,
///         ReaderStream::new(BufReader::new(file)),
///     );
///     let draft = ResourceDraft::builder().name("Readings").build();
///     client
///         .resources()
///         .create("air-quality-2025", &draft)
///         .send_streaming(table)
///         .await?;
///     Ok(())
/// }
/// ```
#[derive(derive_more::Debug)]
pub struct FileStream {
    /// The file name.
    pub(crate) file_name: String,
    /// The file's media type.
    pub(crate) media_type: MediaTypeBuf,
    /// How many bytes the file has.
    pub(crate) size: u64,
    /// The content.
    #[debug("..")]
    pub(crate) pieces: Pieces,
}

impl FileStream {
    /// The file `file_name`, whose `size` bytes are read from `pieces`.
    ///
    /// The size has to be exact. It's sent before the content, because the server in the CKAN images doesn't read a
    /// request without one. If `pieces` has more or fewer bytes, the call fails.
    ///
    /// A file whose name ends like that of a PNG, JPEG, GIF or `WebP` image is sent as one.
    #[must_use]
    pub fn new(file_name: impl Into<String>, size: u64, pieces: impl Stream<Item = io::Result<Bytes>> + Send + 'static) -> FileStream {
        let file_name = file_name.into();
        FileStream {
            media_type: media_type_of(&file_name),
            file_name,
            size,
            pieces: SyncWrapper::new(Box::pin(pieces)),
        }
    }

    /// Returns the same file, but sent with this media type. CKAN looks at it only for the image of a group or a user,
    /// and for the site's logo.
    #[must_use]
    pub fn with_media_type(mut self, media_type: &MediaType<'_>) -> FileStream {
        self.media_type = media_type.into();
        self
    }
}
