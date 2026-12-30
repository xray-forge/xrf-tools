use std::path::Path;

use xray_chunk::ChunkWriter;
use xray_level::{LevelAiFile, LevelAiIdentity, LevelAiNodes};
use xrf_error::XrfResult;

/// A whole `level.ai`: its header and every node.
#[derive(Clone, Debug, PartialEq)]
pub struct AiMap {
  pub file: LevelAiFile,
  pub nodes: LevelAiNodes,
}

impl AiMap {
  /// Reads a `level.ai` with its nodes.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not an AI map the engine loads.
  pub fn read_from_path(path: &Path) -> XrfResult<Self> {
    let (file, nodes) = LevelAiFile::read_with_nodes_from_path(&path)?;

    Ok(Self { file, nodes })
  }

  /// Reads the bytes of a `level.ai` with its nodes.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not an AI map the engine loads.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    let (file, nodes) = LevelAiFile::read_with_nodes_from_bytes(bytes)?;

    Ok(Self { file, nodes })
  }

  /// Returns the identity a replacement map keeps while its graph stays the same.
  pub fn get_identity(&self) -> LevelAiIdentity {
    LevelAiIdentity::of(&self.file.header, self.nodes.iter_nodes())
  }

  /// Encodes the map as the bytes of a `level.ai`.
  ///
  /// # Errors
  ///
  /// Returns an error when the node count differs from the header's.
  pub fn get_bytes(&self) -> XrfResult<Vec<u8>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    self.file.write(&self.nodes, &mut writer)?;

    Ok(writer.buffer)
  }
}
