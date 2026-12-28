use xray_chunk::{ChunkReadWrite, ChunkReader, InMemoryChunkDataSource};
use xray_spawn::{SpawnFileKind, SpawnHeaderChunk};
use xrf_error::XrfResult;

use crate::describe::source::ArchiveEntryContainer;

/// Entry opened for reading.
pub enum ArchiveEntryReader {
  /// Loose file, read in place.
  Sliced(ChunkReader),
  /// Entry of a volume, held whole in memory.
  Held(ChunkReader<InMemoryChunkDataSource>),
}

impl ArchiveEntryReader {
  /// Returns the unpacked size of the entry in bytes.
  pub const fn size(&self) -> u64 {
    match self {
      Self::Sliced(reader) => reader.size,
      Self::Held(reader) => reader.size,
    }
  }

  /// Reads a value from the start of the entry, outside any chunk.
  ///
  /// `level.cform` and `level.ai` are not containers: they are a header with the payload behind it.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry is shorter than the value.
  pub fn read_leading<C: ChunkReadWrite>(&mut self) -> XrfResult<C> {
    match self {
      Self::Sliced(reader) => C::read(reader),
      Self::Held(reader) => C::read(reader),
    }
  }

  /// Reads the whole entry as a container of type `C`.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry is not that container.
  pub fn read_container<C: ArchiveEntryContainer>(&mut self) -> XrfResult<C> {
    match self {
      Self::Sliced(reader) => C::read_container(reader),
      Self::Held(reader) => C::read_container(reader),
    }
  }

  /// Reads the id and size of every top-level chunk from the chunk headers alone.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry is not a chunked container, or its chunks do not fill it.
  pub fn read_sections(&mut self) -> XrfResult<Vec<(u32, u64)>> {
    let sections: Vec<(u32, u64)> = match self {
      Self::Sliced(reader) => reader.read_children()?.iter().map(|it| (it.id, it.size)).collect(),
      Self::Held(reader) => reader.read_children()?.iter().map(|it| (it.id, it.size)).collect(),
    };

    Ok(sections)
  }

  /// Reads the header of a game spawn by [`SpawnFileKind::read_game_spawn_header`], or returns `None` when the entry
  /// has none.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry is not a chunked container.
  pub fn read_spawn_header(&mut self) -> XrfResult<Option<SpawnHeaderChunk>> {
    Ok(match self {
      Self::Sliced(reader) => SpawnFileKind::read_game_spawn_header(&reader.read_children()?),
      Self::Held(reader) => SpawnFileKind::read_game_spawn_header(&reader.read_children()?),
    })
  }
}
