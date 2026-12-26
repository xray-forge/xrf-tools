use xrf_error::{XrfError, XrfResult};

use crate::read_write::chunk_read_write::ChunkReadWrite;
use crate::reader::chunk_reader::ChunkReader;
use crate::source::chunk_data_source::ChunkDataSource;

/// Finds a chunk among siblings by its stored id; [`ChunkReader::read_child_by_index`] selects by position instead.
impl<T: ChunkDataSource> ChunkReader<T> {
  /// Returns the first chunk storing `id`, or `None` when no sibling does.
  pub fn find_optional_by_id(chunks: &[Self], id: u32) -> Option<Self> {
    chunks.iter().find(|chunk| chunk.id == id).cloned()
  }

  /// Reads the first chunk storing `id` with `read`, or returns `None` when no sibling stores it.
  ///
  /// Bytes `read` leaves over are not checked here.
  ///
  /// # Errors
  ///
  /// Returns `read`'s error: a chunk that is present but malformed is never treated as absent.
  pub fn read_optional_by_id<R>(
    chunks: &[Self],
    id: u32,
    read: impl FnOnce(&mut Self) -> XrfResult<R>,
  ) -> XrfResult<Option<R>> {
    Self::find_optional_by_id(chunks, id)
      .map(|mut chunk| read(&mut chunk))
      .transpose()
  }

  /// Reads the first chunk storing `id` as `C`, or returns `None` when no sibling stores it.
  ///
  /// # Errors
  ///
  /// Returns an error when the chunk is present and does not read as `C`.
  pub fn read_optional_xr_by_id<C: ChunkReadWrite>(chunks: &[Self], id: u32) -> XrfResult<Option<C>> {
    Self::read_optional_by_id(chunks, id, Self::read_xr)
  }

  /// Returns the first chunk storing `id`.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when no sibling stores it.
  pub fn find_required_by_id(chunks: &[Self], id: u32) -> XrfResult<Self> {
    Self::find_optional_by_id(chunks, id)
      .ok_or_else(|| XrfError::not_found(format!("Chunk with ID {id} was not found")))
  }

  /// Returns the chunk storing the first of `ids` found among the siblings, or `None` when none is; its `id` tells
  /// which matched.
  ///
  /// `ids` is a preference order: an earlier id wins even when a sibling storing a later one comes first.
  pub fn find_one_of_optional_by_id(chunks: &[Self], ids: &[u32]) -> Option<Self> {
    ids.iter().find_map(|&id| Self::find_optional_by_id(chunks, id))
  }

  /// Returns the chunk storing the first of `ids` found among the siblings; its `id` tells which matched.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when no sibling stores any of them.
  pub fn find_one_of_required_by_id(chunks: &[Self], ids: &[u32]) -> XrfResult<Self> {
    Self::find_one_of_optional_by_id(chunks, ids).ok_or_else(|| {
      XrfError::not_found(format!(
        "Chunk with one of IDs {} was not found",
        ids.iter().map(u32::to_string).collect::<Vec<String>>().join(",")
      ))
    })
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use crate::reader::chunk_reader::ChunkReader;
  use crate::source::chunk_memory_source::InMemoryChunkDataSource;

  fn siblings() -> XrfResult<Vec<ChunkReader<InMemoryChunkDataSource>>> {
    let bytes: Vec<u8> = [(3u32, 0u8), (5, 1), (3, 2)]
      .iter()
      .flat_map(|&(id, place)| [&id.to_le_bytes()[..], &1u32.to_le_bytes(), &[place]].concat())
      .collect();

    ChunkReader::from_vec(bytes)?.read_children()
  }

  #[test]
  fn finds_the_first_sibling_storing_an_id() -> XrfResult {
    let mut found: ChunkReader<InMemoryChunkDataSource> = ChunkReader::find_required_by_id(&siblings()?, 3)?;

    assert_eq!(found.read_remaining()?, [0], "the first of the two siblings storing it");
    assert!(ChunkReader::find_optional_by_id(&siblings()?, 4).is_none());
    assert_eq!(
      ChunkReader::find_required_by_id(&siblings()?, 4)
        .expect_err("no sibling stores 4")
        .to_string(),
      "Not found error: Chunk with ID 4 was not found"
    );

    Ok(())
  }

  #[test]
  fn reads_an_optional_chunk_where_a_sibling_stores_it() -> XrfResult {
    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = siblings()?;

    assert_eq!(
      ChunkReader::read_optional_by_id(&chunks, 5, ChunkReader::read_remaining)?,
      Some(vec![1])
    );
    assert_eq!(
      ChunkReader::read_optional_by_id(&chunks, 4, ChunkReader::read_remaining)?,
      None,
      "no sibling stores 4"
    );
    assert!(
      ChunkReader::read_optional_by_id(&chunks, 5, ChunkReader::read_u32_payload).is_err(),
      "a chunk too short for its value is an error, not an absent one"
    );

    Ok(())
  }

  #[test]
  fn prefers_an_earlier_id_over_an_earlier_sibling() -> XrfResult {
    let mut found: ChunkReader<InMemoryChunkDataSource> =
      ChunkReader::find_one_of_required_by_id(&siblings()?, &[4, 5, 3])?;

    assert_eq!(found.id, 5, "4 is stored by no sibling, and 5 is preferred over 3");
    assert_eq!(found.read_remaining()?, [1]);
    assert!(ChunkReader::find_one_of_optional_by_id(&siblings()?, &[1, 2]).is_none());
    assert_eq!(
      ChunkReader::find_one_of_required_by_id(&siblings()?, &[1, 2])
        .expect_err("no sibling stores either")
        .to_string(),
      "Not found error: Chunk with one of IDs 1,2 was not found"
    );

    Ok(())
  }
}
