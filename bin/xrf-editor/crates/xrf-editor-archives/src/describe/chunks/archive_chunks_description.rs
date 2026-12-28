use serde::Serialize;
use xray_chunk::{ChunkDataSource, ChunkReader};
use xrf_error::{XrfError, XrfResult};

use crate::describe::chunks::archive_chunk_node::ArchiveChunkNode;
use crate::describe::source::{ArchiveEntryContainer, ArchiveEntryReader};

/// Chunk tree of a file whose format has no describer.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveChunksDescription {
  /// Chunks in file order.
  pub chunks: Vec<ArchiveChunkNode>,
  /// Number of chunks in the tree, nested ones included.
  pub nodes: usize,
  /// Depth of the deepest branch.
  pub depth: usize,
  /// Unpacked size of the file in bytes, which the chunks fill completely.
  pub size: u64,
}

impl ArchiveChunksDescription {
  /// Reads the chunk tree of an opened entry, or returns `None` when the entry is not a container.
  pub fn of_entry(entry: &mut ArchiveEntryReader) -> Option<Self> {
    entry.read_container::<Self>().ok()
  }
}

impl ArchiveEntryContainer for ArchiveChunksDescription {
  fn read_container<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let size: u64 = reader.size;
    let chunks: Vec<ArchiveChunkNode> = ArchiveChunkNode::of_reader(reader);

    if chunks.is_empty() {
      return Err(XrfError::invalid("The entry is not a chunked container"));
    }

    Ok(Self {
      nodes: ArchiveChunkNode::count(&chunks),
      depth: ArchiveChunkNode::depth(&chunks),
      chunks,
      size,
    })
  }
}
