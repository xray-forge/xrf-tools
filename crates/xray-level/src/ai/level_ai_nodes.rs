use std::io::Write;

use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};

use crate::ai::level_ai_header::LevelAiHeader;
use crate::ai::level_ai_node::LevelAiNode;
use crate::ai::level_ai_version::LevelAiVersion;

/// Every node of a `level.ai`, kept packed as the file stores them and decoded one at a time.
///
/// A map holds up to 1.7 million nodes, so they are not unpacked into records. The packed bytes keep the light bits
/// past the links, so [`Self::write`] returns the file it read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelAiNodes {
  version: LevelAiVersion,
  bytes: Vec<u8>,
}

impl LevelAiNodes {
  /// Reads the nodes a header counts, from just after the header, in the layout its version names.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine refuses the version, or the payload is not exactly the nodes counted.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>, header: &LevelAiHeader) -> XrfResult<Self> {
    let version: LevelAiVersion = LevelAiVersion::from_number(header.version)?;
    let size: u64 = u64::from(header.count) * version.get_node_size();

    if size != reader.read_bytes_remain() {
      return Err(XrfError::invalid(format!(
        "Level AI-map counts {} nodes of {} bytes, but {} bytes follow its header",
        header.count,
        version.get_node_size(),
        reader.read_bytes_remain()
      )));
    }

    Ok(Self {
      version,
      bytes: reader.read_bytes(size as usize)?,
    })
  }

  /// Packs `nodes` in order in `version`'s layout.
  ///
  /// # Errors
  ///
  /// Returns an error when a node holds a value its layout has no room for.
  pub fn from_nodes(version: LevelAiVersion, nodes: &[LevelAiNode]) -> XrfResult<Self> {
    let size: usize = version.get_node_size() as usize;
    let mut bytes: Vec<u8> = vec![0; nodes.len() * size];

    for (node, packed) in nodes.iter().zip(bytes.chunks_exact_mut(size)) {
      node.encode(packed, version.get_node_layout())?;
    }

    Ok(Self { version, bytes })
  }

  /// Returns the version whose layout the nodes are packed in.
  pub fn get_version(&self) -> LevelAiVersion {
    self.version
  }

  /// Returns the node count.
  pub fn get_count(&self) -> usize {
    self.bytes.len() / self.version.get_node_size() as usize
  }

  /// Decodes the node at `index`, or `None` past the end.
  pub fn get_node(&self, index: usize) -> Option<LevelAiNode> {
    self
      .get_packed(index)
      .map(|bytes| LevelAiNode::decode(bytes, self.version.get_node_layout()))
  }

  /// Decodes only the [`LevelAiNode::links`] of the node at `index`, for walks over many nodes.
  pub fn get_links(&self, index: usize) -> Option<[u32; 4]> {
    self
      .get_packed(index)
      .map(|bytes| LevelAiNode::decode_links(bytes, self.version.get_node_layout()))
  }

  /// Decodes only the [`LevelAiNode::packed_xz`] of the node at `index`.
  pub fn get_packed_xz(&self, index: usize) -> Option<u32> {
    self
      .get_packed(index)
      .map(|bytes| LevelAiNode::decode_cell(bytes, self.version.get_node_layout()))
  }

  /// Iterates every node in order.
  pub fn iter_nodes(&self) -> impl Iterator<Item = LevelAiNode> + '_ {
    self
      .bytes
      .chunks_exact(self.version.get_node_size() as usize)
      .map(|bytes| LevelAiNode::decode(bytes, self.version.get_node_layout()))
  }

  /// Returns the packed bytes of the node at `index`, or `None` past the end.
  fn get_packed(&self, index: usize) -> Option<&[u8]> {
    let size: usize = self.version.get_node_size() as usize;
    let start: usize = index.checked_mul(size)?;

    self.bytes.get(start..start.checked_add(size)?)
  }

  /// Writes the nodes back as they were read.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    Ok(writer.write_all(&self.bytes)?)
  }
}
