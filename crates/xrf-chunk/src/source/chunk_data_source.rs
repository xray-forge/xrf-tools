use std::io::{Error as IoError, ErrorKind, Read, Result as IoResult, SeekFrom};
use std::ops::RangeBounds;

/// A seekable window of bytes a [`crate::ChunkReader`] reads from, which can cut sub-windows for its children.
///
/// `start_pos`, `cursor_pos` and `end_pos` use the source's own coordinates: offsets into the file for a
/// [`fileslice::FileSlice`], offsets from the window's start for an [`crate::InMemoryChunkDataSource`]. Seeking and
/// slicing always count from the window's start.
pub trait ChunkDataSource: Read + Clone {
  /// Returns the start of this window.
  fn start_pos(&self) -> u64;

  /// Returns the position of the next byte to read.
  fn cursor_pos(&self) -> u64;

  /// Returns the end of this window, exclusive.
  fn end_pos(&self) -> u64;

  /// Moves the cursor, with `SeekFrom::Start(0)` at the window's first byte.
  fn set_seek(&mut self, pos: SeekFrom) -> IoResult<u64>;

  /// Returns the cursor's offset from the window's start.
  fn get_seek(&mut self) -> IoResult<u64>;

  /// Returns a sub-window over the same bytes, addressed from this window's start, with its cursor at its own start.
  fn slice<T: RangeBounds<u64>>(&self, range: T) -> Self;

  /// Reads exactly `count` bytes from the cursor.
  fn read_bytes(&mut self, count: usize) -> IoResult<Vec<u8>> {
    let mut buffer: Vec<u8> = vec![0; count];

    self.read_exact(&mut buffer)?;

    Ok(buffer)
  }

  /// Passes the next `count` bytes to `visit` and moves past them.
  ///
  /// An in-memory source lends them without a copy; this default reads them into a buffer.
  fn read_with<R>(&mut self, count: usize, visit: impl FnOnce(&[u8]) -> R) -> IoResult<R> {
    Ok(visit(&self.read_bytes(count)?))
  }

  /// Reads as [`Self::read_with`] does at a window-local offset, without moving this source's cursor.
  ///
  /// # Errors
  ///
  /// Returns an `InvalidInput` error when the range ends past `u64`, or the read's error.
  fn read_at_with<R>(&self, offset: u64, count: usize, visit: impl FnOnce(&[u8]) -> R) -> IoResult<R> {
    let end: u64 = offset.checked_add(count as u64).ok_or_else(|| {
      IoError::new(
        ErrorKind::InvalidInput,
        format!("A read of {count} bytes at {offset} ends past the largest offset"),
      )
    })?;

    self.slice(offset..end).read_with(count, visit)
  }
}
