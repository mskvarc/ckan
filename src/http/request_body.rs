//! The body of a request that's sent piece by piece.

use crate::http::file_stream::Pieces;
use bytes::Bytes;
use http_body::{Body, Frame, SizeHint};
use std::{
    io,
    pin::Pin,
    task::{Context, Poll, ready},
};

/// The body of a request that's sent piece by piece: a file with what goes before and after it, or bytes in memory.
///
/// Its size is always known, and [`Body::size_hint`] tells you what it is. A transport has to send it as
/// `Content-Length`, because the server in the CKAN images doesn't read a request without one.
#[derive(derive_more::Debug)]
pub struct RequestBody {
    /// What goes before the file. It has the arguments in it, and one of them can be a password.
    #[debug("{} bytes", before.len())]
    before: Bytes,
    /// The file.
    #[debug("..")]
    file: Option<Pieces>,
    /// How many bytes of the file are still to come.
    remaining: u64,
    /// What goes after the file.
    #[debug("{} bytes", after.len())]
    after: Bytes,
}

/// A file doesn't have the size that was given for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the file does not have the size that was given")]
struct WrongSize;

impl RequestBody {
    /// The `size` bytes of `file`, with `before` and `after` around them.
    pub(crate) const fn around(before: Bytes, file: Pieces, size: u64, after: Bytes) -> RequestBody {
        RequestBody {
            before,
            file: Some(file),
            remaining: size,
            after,
        }
    }

    /// Counts a piece of the file, and fails if the file gets longer than it was said to be.
    fn count(&mut self, piece: Bytes) -> io::Result<Bytes> {
        self.remaining = u64::try_from(piece.len())
            .ok()
            .and_then(|length| self.remaining.checked_sub(length))
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, WrongSize))?;
        Ok(piece)
    }
}

// There's no derive for this: bytes in memory are a body without a file.
impl From<Bytes> for RequestBody {
    fn from(bytes: Bytes) -> RequestBody {
        RequestBody {
            before: bytes,
            file: None,
            remaining: 0,
            after: Bytes::new(),
        }
    }
}

impl Body for RequestBody {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<io::Result<Frame<Bytes>>>> {
        if !self.before.is_empty() {
            return Poll::Ready(Some(Ok(Frame::data(self.before.split_off(0)))));
        }
        if let Some(file) = &mut self.file {
            if let Some(piece) = ready!(file.get_mut().as_mut().poll_next(context)) {
                return Poll::Ready(Some(piece.and_then(|piece| self.count(piece)).map(Frame::data)));
            }
            self.file = None;
            if self.remaining != 0 {
                return Poll::Ready(Some(Err(io::Error::new(io::ErrorKind::UnexpectedEof, WrongSize))));
            }
        }
        let after = self.after.split_off(0);
        Poll::Ready((!after.is_empty()).then_some(Ok(Frame::data(after))))
    }

    fn is_end_stream(&self) -> bool {
        self.before.is_empty() && self.file.is_none() && self.after.is_empty()
    }

    fn size_hint(&self) -> SizeHint {
        let around = u64::try_from(self.before.len() + self.after.len()).unwrap_or(u64::MAX);
        SizeHint::with_exact(self.remaining.saturating_add(around))
    }
}

#[cfg(test)]
mod tests {
    use crate::http::{FileStream, request_body::RequestBody};
    use bytes::Bytes;
    use futures_core::Stream;
    use http_body::Body;
    use std::{
        collections::VecDeque,
        io,
        pin::Pin,
        task::{Context, Poll, Waker},
    };

    /// Pieces that are all there from the start.
    struct Ready(VecDeque<&'static str>);

    impl Stream for Ready {
        type Item = io::Result<Bytes>;

        fn poll_next(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Option<io::Result<Bytes>>> {
            Poll::Ready(self.0.pop_front().map(|piece| Ok(piece.into())))
        }
    }

    /// Everything the body sends, or the first error.
    fn sent(pieces: &[&'static str], size: u64) -> io::Result<String> {
        let file = FileStream::new("a.csv", size, Ready(pieces.iter().copied().collect()));
        let mut body = RequestBody::around("<".into(), file.pieces, file.size, ">".into());
        let announced = body.size_hint().exact().unwrap();
        let mut sent = String::new();
        let mut context = Context::from_waker(Waker::noop());
        while let Poll::Ready(Some(frame)) = Pin::new(&mut body).poll_frame(&mut context) {
            sent.push_str(str::from_utf8(&frame?.into_data().unwrap()).unwrap());
        }
        assert!(body.is_end_stream());
        assert_eq!(sent.len() as u64, announced);
        Ok(sent)
    }

    #[test]
    fn a_file_is_sent_with_what_is_around_it() {
        assert_eq!(sent(&["a,b\n", "", "1,2\n"], 8).unwrap(), "<a,b\n1,2\n>");
        assert_eq!(sent(&[], 0).unwrap(), "<>");
    }

    #[test]
    fn a_file_of_another_size_than_was_given_is_an_error() {
        assert_eq!(sent(&["a,b\n"], 5).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        assert_eq!(sent(&["a,b\n"], 3).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn the_debug_form_of_a_body_does_not_show_what_is_in_it() {
        let body = RequestBody::from(Bytes::from_static(br#"{"password":"hunter2"}"#));
        assert!(!format!("{body:?}").contains("hunter2"));
    }

    #[test]
    fn bytes_in_memory_are_a_body_of_their_size() {
        let mut body = RequestBody::from(Bytes::from_static(b"{}"));
        assert_eq!(body.size_hint().exact(), Some(2));
        let mut context = Context::from_waker(Waker::noop());
        let Poll::Ready(Some(Ok(frame))) = Pin::new(&mut body).poll_frame(&mut context) else {
            panic!("the bytes are there");
        };
        assert_eq!(frame.into_data().unwrap(), "{}");
        assert!(body.is_end_stream());
    }
}
