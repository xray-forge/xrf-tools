use std::io::{Read, SeekFrom};

use fileslice::FileSlice;
use xrf_error::{XrfError, XrfResult};

use crate::bytes::xray_bytes::XrayBytes;
use crate::chunk_constants::{CHUNK_HEADER_SIZE, CHUNK_ID_COMPRESSED_MASK, CHUNK_ID_FIELD_SIZE};
use crate::reader::chunk_children::ChunkChildren;
use crate::reader::chunk_reader::ChunkReader;
use crate::reader::chunk_trailing::ChunkTrailing;
use crate::source::chunk_data_source::ChunkDataSource;

/// Walks the child chunks laid out back to back in a reader's payload, each cut as a window of the same source.
///
/// Advances the parent reader's cursor past every child it hands over, and stops at the first malformed header,
/// handing over its error once.
pub struct ChunkIterator<'a, T: ChunkDataSource = FileSlice> {
  pub reader: &'a mut ChunkReader<T>,
  failed: bool,
  /// Whether a chunk whose id carries `CFS_CompressMark` is handed over rather than refused.
  is_compression_accepted: bool,
}

impl<'a, T: ChunkDataSource> ChunkIterator<'a, T> {
  /// Iterates from the start of the reader's payload.
  pub fn from_start(reader: &'a mut ChunkReader<T>) -> XrfResult<Self> {
    reader.reset_pos()?;

    Ok(Self::from_current(reader))
  }

  /// Iterates from the start, handing over a compressed chunk as the bytes it is stored as.
  pub fn from_start_including_compressed(reader: &'a mut ChunkReader<T>) -> XrfResult<Self> {
    Ok(Self {
      is_compression_accepted: true,
      ..Self::from_start(reader)?
    })
  }

  /// Iterates from wherever the reader's cursor already is.
  pub fn from_current(reader: &'a mut ChunkReader<T>) -> Self {
    Self {
      reader,
      failed: false,
      is_compression_accepted: false,
    }
  }

  /// Walks every child, and on the first malformed header hands back the bytes from the last good boundary instead of
  /// the error, leaving the parent's cursor at that boundary.
  pub fn collect_with_trailing(mut self) -> XrfResult<ChunkChildren<T>> {
    let total: u64 = self.reader.data.end_pos().saturating_sub(self.reader.data.start_pos());
    let mut chunks: Vec<ChunkReader<T>> = Vec::new();
    let mut consumed: u64 = 0;

    for chunk in self.by_ref() {
      match chunk {
        Ok(chunk) => {
          consumed = chunk.position.saturating_add(chunk.size);
          chunks.push(chunk);
        }
        Err(error) => {
          self.reader.data.set_seek(SeekFrom::Start(consumed))?;

          return Ok(ChunkChildren {
            chunks,
            trailing: Some(ChunkTrailing {
              position: consumed,
              size: total.saturating_sub(consumed),
              data: self.reader.data.slice(consumed..total),
              error,
            }),
          });
        }
      }
    }

    Ok(ChunkChildren { chunks, trailing: None })
  }

  fn fail(&mut self, error: XrfError) -> Option<XrfResult<ChunkReader<T>>> {
    self.failed = true;

    Some(Err(error))
  }
}

impl<T: ChunkDataSource> Iterator for ChunkIterator<'_, T> {
  type Item = XrfResult<ChunkReader<T>>;

  fn next(&mut self) -> Option<Self::Item> {
    if self.failed || self.reader.is_ended() {
      return None;
    }

    let remaining: u64 = self.reader.read_bytes_remain();

    if remaining < CHUNK_HEADER_SIZE {
      return self.fail(XrfError::new_invalid_error(format!(
        "Incomplete chunk header at position {}, expected {} bytes but only {} remain",
        self.reader.cursor_pos(),
        CHUNK_HEADER_SIZE,
        remaining
      )));
    }

    // One read for the whole header: over a file each read is a call into the kernel.
    let mut header: [u8; CHUNK_HEADER_SIZE as usize] = [0; CHUNK_HEADER_SIZE as usize];

    if let Err(error) = self.reader.read_exact(&mut header) {
      return self.fail(error.into());
    }

    let id: u32 = XrayBytes::read_u32(&header);
    let size: u32 = XrayBytes::read_u32(&header[CHUNK_ID_FIELD_SIZE as usize..]);

    let position: u64 = match self.reader.data.get_seek() {
      Ok(position) => position,
      Err(error) => return self.fail(error.into()),
    };

    if id & CHUNK_ID_COMPRESSED_MASK != 0 && !self.is_compression_accepted {
      return self.fail(XrfError::new_unsupported_error(format!(
        "Compressed chunk {id:#010x} at position {position}"
      )));
    }

    let end_position: u64 = match position.checked_add(u64::from(size)) {
      Some(end_position) => end_position,
      None => {
        return self.fail(XrfError::new_invalid_error(format!(
          "Chunk {id:#010x} size {size} overflows its position {position}"
        )));
      }
    };

    if end_position > self.reader.end_pos() {
      return self.fail(XrfError::new_invalid_error(format!(
        "Chunk {id:#010x} at position {position} declares {size} bytes, {} remain before source end {}",
        self.reader.end_pos().saturating_sub(position),
        self.reader.end_pos()
      )));
    }

    if let Err(error) = self.reader.data.set_seek(SeekFrom::Current(i64::from(size))) {
      return self.fail(error.into());
    }

    Some(Ok(ChunkReader {
      id,
      size: u64::from(size),
      position,
      data: self.reader.data.slice(position..end_position),
    }))
  }
}

#[cfg(test)]
mod tests {
  use std::io::SeekFrom;

  use xrf_error::XrfResult;

  use crate::reader::chunk_reader::ChunkReader;
  use crate::source::chunk_data_source::ChunkDataSource;
  use crate::source::chunk_memory_source::InMemoryChunkDataSource;

  #[test]
  fn rejects_incomplete_chunk_header() -> XrfResult {
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[0, 0, 0])?;
    let error: String = reader
      .read_children()
      .expect_err("Expected incomplete chunk header to fail")
      .to_string();

    assert!(error.contains("Incomplete chunk header"), "Unexpected error: {error}");

    Ok(())
  }

  #[test]
  fn rejects_chunk_data_beyond_source_end() -> XrfResult {
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[1, 0, 0, 0, 10, 0, 0, 0, 0, 0])?;
    let error: String = reader
      .read_children()
      .expect_err("Expected oversized chunk to fail")
      .to_string();

    // States what remains, so a reader need not subtract.
    assert!(
      error.contains("declares 10 bytes, 2 remain before source end 10"),
      "Unexpected error: {error}"
    );

    Ok(())
  }

  #[test]
  fn rejects_cursor_position_beyond_source_end() -> XrfResult {
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[0, 0, 0])?;
    reader.data.set_seek(SeekFrom::Start(4))?;

    assert!(!reader.is_ended());
    assert!(reader.assert_read("Reader overrun must fail").is_err());

    let error: String = super::ChunkIterator::from_current(&mut reader)
      .next()
      .expect("Expected overrun reader to produce an error")
      .expect_err("Expected overrun reader to fail")
      .to_string();

    assert!(error.contains("Incomplete chunk header"), "Unexpected error: {error}");

    Ok(())
  }
}
