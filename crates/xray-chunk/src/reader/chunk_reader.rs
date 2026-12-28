use std::fmt;
use std::io::{Read, SeekFrom};
use std::path::Path;
use std::sync::Arc;

use fileslice::FileSlice;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};

use crate::iterator::chunk_iterator::ChunkIterator;
use crate::reader::chunk_children::ChunkChildren;
use crate::source::chunk_data_source::ChunkDataSource;
use crate::source::chunk_memory_source::InMemoryChunkDataSource;

/// One chunk: the id and payload size from its header, the payload's position, and a window over its bytes.
///
/// A reader opened over a whole source has id 0 and spans the source; [`ChunkIterator`] cuts its children from that
/// window.
#[derive(Clone)]
pub struct ChunkReader<T: ChunkDataSource = FileSlice> {
  pub id: u32,
  /// Payload bytes, excluding the header.
  pub size: u64,
  /// Payload start, counted from the parent window's start; for a reader opened over a file slice, the slice's offset
  /// in its file.
  pub position: u64,
  pub data: T,
}

impl ChunkReader<FileSlice> {
  /// Creates a reader over a file slice.
  ///
  /// # Errors
  ///
  /// Returns an error when the slice is empty; see [`Self::from_source`].
  pub fn from_slice(slice: FileSlice) -> XrfResult<Self> {
    if slice.is_empty() {
      return Err(Self::empty_source_error());
    }

    Ok(Self {
      id: 0,
      size: slice.len() as u64,
      position: slice.start_pos(),
      data: slice,
    })
  }

  /// Creates a reader over a file on disk that reads positionally instead of loading the file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or is empty; see [`Self::from_source`].
  pub fn from_path(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::from_slice(FileSlice::new(open_file(&path, "Chunked file was not opened")?))
  }
}

impl ChunkReader<InMemoryChunkDataSource> {
  /// Creates a reader over the whole file, loaded into memory.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is empty; see [`Self::from_source`].
  pub fn from_file(file: File) -> XrfResult<Self> {
    let mut slice: FileSlice = FileSlice::new(file);
    let mut buffer: Vec<u8> = Vec::with_capacity(slice.len());

    slice.read_to_end(&mut buffer)?;

    Self::from_vec(buffer)
  }

  /// Creates a reader over a copy of `buf`. Prefer [`Self::from_vec`] when the bytes are already owned.
  ///
  /// # Errors
  ///
  /// Returns an error when the buffer is empty; see [`Self::from_source`].
  pub fn from_bytes(buf: &[u8]) -> XrfResult<Self> {
    Self::from_source(InMemoryChunkDataSource::from_buffer(buf))
  }

  /// Creates a reader over owned bytes without copying them.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are empty; see [`Self::from_source`].
  pub fn from_vec(buf: Vec<u8>) -> XrfResult<Self> {
    Self::from_source(InMemoryChunkDataSource::from_vec(buf))
  }

  /// Creates a reader over shared bytes without copying them.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are empty; see [`Self::from_source`].
  pub fn from_shared(buf: Arc<Vec<u8>>) -> XrfResult<Self> {
    Self::from_source(InMemoryChunkDataSource::from_shared(buf))
  }

  /// Creates a reader over an in-memory chunk data source.
  ///
  /// Every constructor refuses an empty source, because the smallest chunked file is an eight-byte header. An empty
  /// child chunk is valid: [`ChunkIterator`] cuts children without this check.
  ///
  /// # Errors
  ///
  /// Returns an error when the source is empty.
  pub fn from_source(source: InMemoryChunkDataSource) -> XrfResult<Self> {
    if source.is_empty() {
      return Err(Self::empty_source_error());
    }

    Ok(Self {
      id: 0,
      size: source.len(),
      position: 0,
      data: source,
    })
  }
}

impl<T: ChunkDataSource> ChunkReader<T> {
  /// Returns the cursor position in the source's own coordinates; see [`ChunkDataSource`].
  pub fn cursor_pos(&self) -> u64 {
    self.data.cursor_pos()
  }

  /// Returns the end position in the source's own coordinates; see [`ChunkDataSource`].
  pub fn end_pos(&self) -> u64 {
    self.data.end_pos()
  }

  /// Returns whether the cursor has reached the end of this chunk.
  pub fn is_ended(&self) -> bool {
    self.data.cursor_pos() == self.data.end_pos()
  }

  /// Returns whether at least one byte remains before the end of this chunk.
  pub fn has_data(&self) -> bool {
    self.data.cursor_pos() < self.data.end_pos()
  }

  /// Returns the number of bytes consumed from this chunk.
  pub fn read_bytes_len(&self) -> u64 {
    self.data.cursor_pos().saturating_sub(self.data.start_pos())
  }

  /// Returns the number of bytes remaining from the current cursor.
  pub fn read_bytes_remain(&self) -> u64 {
    self.data.end_pos().saturating_sub(self.data.cursor_pos())
  }

  /// Resets the cursor to the beginning of this chunk.
  pub fn reset_pos(&mut self) -> XrfResult<u64> {
    Ok(self.data.set_seek(SeekFrom::Start(0))?)
  }

  /// Reads the child at zero-based position `index`, scanning from the start of this chunk.
  ///
  /// The position is an ordinal, not a stored id; [`Self::find_required_by_id`] matches ids. Leaves this reader's
  /// cursor after the last scanned child.
  ///
  /// # Errors
  ///
  /// Returns an error when child iteration fails or no child sits at that position.
  pub fn read_child_by_index(&mut self, index: u32) -> XrfResult<Self> {
    for (position, chunk) in ChunkIterator::from_start(self)?.enumerate() {
      let chunk: Self = chunk?;

      if index as usize == position {
        return Ok(chunk);
      }
    }

    Err(XrfError::invalid(format!(
      "No child at index {index} in chunk {}",
      self.id
    )))
  }

  /// Returns all children without changing this reader's cursor.
  pub fn list_children(&self) -> XrfResult<Vec<Self>> {
    ChunkIterator::from_start(&mut self.clone())?.collect()
  }

  /// Returns all children, with a compressed one as its marked id and stored bytes.
  ///
  /// [`Self::read_children`] refuses a chunk whose id carries `CFS_CompressMark`, because its payload would otherwise
  /// be misread as plain data. The caller must handle the compressed bytes itself.
  pub fn read_children_including_compressed(&mut self) -> XrfResult<Vec<Self>> {
    ChunkIterator::from_start_including_compressed(self)?.collect()
  }

  /// Returns all children and moves this reader's cursor past them. Fails on the first malformed header.
  pub fn read_children(&mut self) -> XrfResult<Vec<Self>> {
    let children: ChunkChildren<T> = self.read_children_with_trailing()?;

    match children.trailing {
      Some(trailing) => Err(trailing.error),
      None => Ok(children.chunks),
    }
  }

  /// Returns all children and, on the first malformed header, the bytes from the last good boundary instead of an
  /// error.
  pub fn read_children_with_trailing(&mut self) -> XrfResult<ChunkChildren<T>> {
    ChunkIterator::from_start(self)?.collect_with_trailing()
  }

  /// Reads as [`Self::read_children_with_trailing`] does, but returns a compressed chunk as its stored bytes; see
  /// [`Self::read_children_including_compressed`].
  pub fn read_children_with_trailing_including_compressed(&mut self) -> XrfResult<ChunkChildren<T>> {
    ChunkIterator::from_start_including_compressed(self)?.collect_with_trailing()
  }

  /// Verifies that the cursor consumed the entire chunk.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the number of unread bytes.
  #[inline]
  pub fn ensure_read(&self, message: &str) -> XrfResult {
    if self.is_ended() {
      Ok(())
    } else {
      Err(XrfError::invalid(format!(
        "Chunk is not ended, {} bytes remain: {message}",
        self.read_bytes_remain()
      )))
    }
  }

  /// Returns the one error every constructor gives for an empty source.
  fn empty_source_error() -> XrfError {
    XrfError::invalid("Failed to create chunk from empty source")
  }
}

impl<T: ChunkDataSource> Read for ChunkReader<T> {
  fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
    self.data.read(buf)
  }

  /// Delegates to the source, which for bytes in memory reserves once instead of growing by probing reads.
  fn read_to_end(&mut self, buf: &mut Vec<u8>) -> std::io::Result<usize> {
    self.data.read_to_end(buf)
  }
}

/// Prints the header and position without the payload bytes.
impl<T: ChunkDataSource> fmt::Debug for ChunkReader<T> {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ChunkReader")
      .field("id", &self.id)
      .field("size", &self.size)
      .field("position", &self.position)
      .finish_non_exhaustive()
  }
}

#[cfg(test)]
mod tests {
  use fileslice::FileSlice;
  use xrf_error::XrfResult;
  use xrf_testing::GeneratedResources;

  use crate::reader::chunk_children::ChunkChildren;
  use crate::reader::chunk_reader::ChunkReader;
  use crate::source::chunk_memory_source::InMemoryChunkDataSource;

  fn new_chunk_bytes(id: u32, payload: &[u8]) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::with_capacity(8 + payload.len());

    bytes.extend_from_slice(&id.to_le_bytes());
    bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    bytes.extend_from_slice(payload);

    bytes
  }

  const EMPTY_SOURCE_ERROR: &str = "Invalid error: Failed to create chunk from empty source";

  #[test]
  fn rejects_an_empty_source() -> XrfResult {
    // File-backed to cover the empty sources that come from a file and from a slice of it.
    let path: String = GeneratedResources::sample_name(file!(), "rejects_an_empty_source");

    GeneratedResources::write(&path, b"")?;

    let file: FileSlice = GeneratedResources::open_slice(&path)?;

    assert_eq!(file.start_pos(), 0);
    assert_eq!(file.end_pos(), 0);

    assert_eq!(
      ChunkReader::from_slice(file)
        .expect_err("File should be empty and fail to read data")
        .to_string(),
      EMPTY_SOURCE_ERROR
    );
    assert_eq!(
      ChunkReader::from_file(GeneratedResources::open(&path)?)
        .expect_err("Expect the file-to-memory path to refuse an empty file")
        .to_string(),
      EMPTY_SOURCE_ERROR
    );

    Ok(())
  }

  #[test]
  fn rejects_an_empty_in_memory_source() -> XrfResult {
    // An archived entry arrives as bytes, so an empty one must be refused as an empty file is.
    for result in [
      ChunkReader::from_bytes(&[]),
      ChunkReader::from_vec(Vec::new()),
      ChunkReader::from_source(InMemoryChunkDataSource::from_buffer(&[])),
    ] {
      assert_eq!(
        result
          .expect_err("Expect an in-memory constructor to refuse empty bytes")
          .to_string(),
        EMPTY_SOURCE_ERROR
      );
    }

    Ok(())
  }

  #[test]
  fn accepts_a_child_that_declares_no_payload() -> XrfResult {
    // Only an empty source is refused; an empty chunk is valid.
    let reader: ChunkReader<InMemoryChunkDataSource> =
      ChunkReader::from_bytes(&new_chunk_bytes(0, &[]))?.read_child_by_index(0)?;

    assert_eq!(reader.size, 0);
    assert!(reader.is_ended());

    Ok(())
  }

  #[test]
  fn reads_a_single_empty_child() -> XrfResult {
    // File-backed to cover reading through a `FileSlice`.
    let path: String = GeneratedResources::sample_name(file!(), "reads_a_single_empty_child.chunk");

    GeneratedResources::write(&path, new_chunk_bytes(0, &[]))?;

    let file: FileSlice = GeneratedResources::open_slice(&path)?;

    assert_eq!(file.start_pos(), 0);
    assert_eq!(file.end_pos(), 8);

    let reader: ChunkReader = ChunkReader::from_slice(file)?.read_child_by_index(0)?;

    assert!(reader.is_ended(), "Expect empty chunk");

    Ok(())
  }

  #[test]
  fn refuses_a_child_index_past_the_last_child() -> XrfResult {
    let error: String = ChunkReader::from_bytes(&new_chunk_bytes(9, &[]))?
      .read_child_by_index(1)
      .expect_err("Expect the one child to sit at index 0 only")
      .to_string();

    assert_eq!(error, "Invalid error: No child at index 1 in chunk 0");

    Ok(())
  }

  #[test]
  fn reads_five_empty_children() -> XrfResult {
    let bytes: Vec<u8> = (0..5).map(|id| new_chunk_bytes(id, &[])).collect::<Vec<_>>().concat();
    let children: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_bytes(&bytes)?.list_children()?;

    assert_eq!(children.len(), 5, "Expect five chunks");
    assert!(children.iter().all(|child| child.size == 0));

    Ok(())
  }

  #[test]
  fn reads_children_in_declaration_order() -> XrfResult {
    // Descending ids catch a reader that sorts them.
    let bytes: Vec<u8> = [4, 3, 2, 1, 0].map(|id| new_chunk_bytes(id, &[])).concat();
    let children: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_bytes(&bytes)?.list_children()?;

    assert_eq!(children.len(), 5, "Expect five chunks");
    assert_eq!(
      children.iter().map(|child| child.id).collect::<Vec<u32>>(),
      vec![4, 3, 2, 1, 0]
    );
    assert!(children.iter().all(|child| child.size == 0));

    Ok(())
  }

  #[test]
  fn reads_children_with_payloads() -> XrfResult {
    let single: Vec<u8> = new_chunk_bytes(0, &[0xFF; 8]);
    let children: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_bytes(&single)?.list_children()?;

    assert_eq!(children.len(), 1, "Expect single chunk");
    assert_eq!(children.first().unwrap().size, 8);

    // Uneven sizes with an empty child mid-way catch a reader that reuses a size or skips a fixed stride.
    let sizes: [usize; 5] = [8, 24, 16, 0, 40];
    let five: Vec<u8> = sizes
      .iter()
      .enumerate()
      .map(|(id, size)| new_chunk_bytes(id as u32, &vec![0xFF; *size]))
      .collect::<Vec<_>>()
      .concat();
    let children: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_bytes(&five)?.list_children()?;

    assert_eq!(children.len(), 5, "Expect five chunks");
    assert_eq!(
      children.iter().map(|child| child.size).collect::<Vec<u64>>(),
      sizes.iter().map(|size| *size as u64).collect::<Vec<u64>>()
    );

    Ok(())
  }

  #[test]
  fn reports_no_trailing_for_a_well_formed_sequence() -> XrfResult {
    let bytes: Vec<u8> = [new_chunk_bytes(0, &[0xFF; 8]), new_chunk_bytes(1, &[0xEE; 4])].concat();
    let ChunkChildren {
      chunks: children,
      trailing,
    } = ChunkReader::from_bytes(&bytes)?.read_children_with_trailing()?;

    assert_eq!(children.len(), 2);
    assert!(trailing.is_none(), "Expect a complete sequence to leave nothing over");

    Ok(())
  }

  #[test]
  fn reports_trailing_bytes_instead_of_failing() -> XrfResult {
    let mut bytes: Vec<u8> = new_chunk_bytes(7, &[0xFF; 8]);

    bytes.extend_from_slice(b"leftover");

    let ChunkChildren {
      chunks: children,
      trailing,
    } = ChunkReader::from_bytes(&bytes)?.read_children_with_trailing()?;
    let trailing = trailing.expect("Expect the unaccounted bytes to be reported");

    assert_eq!(children.len(), 1, "Expect the well-formed chunk to still be read");
    assert_eq!(trailing.position, 16, "Expect the offset of the first unaccounted byte");
    assert_eq!(trailing.size, 8);

    let strict: String = ChunkReader::from_bytes(&bytes)?
      .read_children()
      .expect_err("Expected the strict walk to reject unaccounted trailing bytes")
      .to_string();

    assert_eq!(
      strict,
      trailing.error.to_string(),
      "Expect the strict walk to fail with exactly the error the tolerant one hands back"
    );

    Ok(())
  }

  #[test]
  fn reports_trailing_bytes_too_short_for_a_header() -> XrfResult {
    let mut bytes: Vec<u8> = new_chunk_bytes(7, &[0xFF; 8]);

    bytes.extend_from_slice(b"\r\n");

    let ChunkChildren {
      chunks: children,
      trailing,
    } = ChunkReader::from_bytes(&bytes)?.read_children_with_trailing()?;
    let trailing = trailing.expect("Expect a fragment shorter than a header to be reported, not swallowed");

    assert_eq!(children.len(), 1);
    assert_eq!(trailing.position, 16);
    assert_eq!(trailing.size, 2);
    assert!(
      trailing.error.to_string().contains("Incomplete chunk header"),
      "Unexpected error: {}",
      trailing.error
    );

    Ok(())
  }

  #[test]
  fn leaves_the_cursor_at_the_last_well_formed_child() -> XrfResult {
    let mut bytes: Vec<u8> = new_chunk_bytes(7, &[0xFF; 8]);

    bytes.extend_from_slice(b"leftover");

    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&bytes)?;

    reader.read_children_with_trailing()?;

    assert_eq!(
      reader.read_bytes_len(),
      16,
      "Expect the reader to have consumed the child sequence and nothing after it"
    );

    Ok(())
  }
}
