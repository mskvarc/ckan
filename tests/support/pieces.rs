//! A file of any size that's never in memory as a whole.

use bytes::Bytes;
use futures_core::Stream;
use std::{
    io,
    pin::Pin,
    task::{Context, Poll},
};

/// How many bytes the file has before it repeats itself. It's a prime number, so a piece that's lost, repeated or out
/// of place shows up.
const PERIOD: u64 = 251;
/// How many bytes are in a piece.
const PIECE: u64 = 65_536;

/// The bytes of the file that are still to come.
#[derive(Debug)]
pub(crate) struct Pieces {
    position: u64,
    size: u64,
}

impl Pieces {
    /// A file of `size` bytes.
    pub(crate) const fn of(size: u64) -> Pieces {
        Pieces { position: 0, size }
    }

    /// The next `length` bytes, or fewer at the end.
    fn take(&mut self, length: u64) -> Bytes {
        let end = self.size.min(self.position + length);
        let piece = (self.position..end).map(|position| u8::try_from(position % PERIOD).unwrap()).collect();
        self.position = end;
        piece
    }

    /// Checks that `piece` is what comes next.
    pub(crate) fn assert_continues_with(&mut self, piece: &Bytes) {
        let position = self.position;
        assert!(self.take(piece.len() as u64) == piece, "another piece comes at byte {position}");
    }

    /// Checks that nothing is left.
    pub(crate) fn assert_at_end(&self) {
        assert_eq!(self.position, self.size);
    }
}

impl Stream for Pieces {
    type Item = io::Result<Bytes>;

    fn poll_next(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Option<io::Result<Bytes>>> {
        let piece = self.take(PIECE);
        Poll::Ready((!piece.is_empty()).then_some(Ok(piece)))
    }
}
