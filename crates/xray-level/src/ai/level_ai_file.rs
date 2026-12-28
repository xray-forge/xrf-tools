use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};

use crate::ai::level_ai_header::LevelAiHeader;
use crate::ai::level_ai_nodes::LevelAiNodes;

/// AI map of a level, `level.ai`: a header and the nodes it counts.
///
/// The plain reads stop at the 56-byte header; the `with_nodes` reads also return the nodes as [`LevelAiNodes`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelAiFile {
  pub header: LevelAiHeader,
}

impl LevelAiFile {
  /// File name of the AI map in a level's directory, `LEVEL_GRAPH_NAME`.
  pub const FILE_NAME: &'static str = "level.ai";

  /// Reads the header from a path.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(Self::open(path.as_ref())?)
  }

  /// Reads the header from an open file.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads the header from bytes in memory.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads the header from a chunk reader over any data source.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      header: reader.read_xr()?,
    })
  }

  /// Reads the header and every node it counts from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, the engine refuses its version, or the nodes are not exactly the
  /// rest of it.
  pub fn read_with_nodes_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<(Self, LevelAiNodes)> {
    Self::read_with_nodes_from_chunk(&mut ChunkReader::from_file(Self::open(path.as_ref())?)?)
  }

  /// Reads the header and every node it counts from bytes in memory.
  ///
  /// # Errors
  ///
  /// See [`Self::read_with_nodes_from_path`].
  pub fn read_with_nodes_from_bytes(bytes: Vec<u8>) -> XrfResult<(Self, LevelAiNodes)> {
    Self::read_with_nodes_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads the header and every node it counts from a chunk reader over any data source.
  ///
  /// # Errors
  ///
  /// See [`Self::read_with_nodes_from_path`].
  pub fn read_with_nodes_from_chunk<D: ChunkDataSource>(
    reader: &mut ChunkReader<D>,
  ) -> XrfResult<(Self, LevelAiNodes)> {
    let file: Self = Self::read_from_chunk(reader)?;
    let nodes: LevelAiNodes = LevelAiNodes::read_from_chunk(reader, &file.header)?;

    Ok((file, nodes))
  }

  /// Writes the header, then the nodes.
  ///
  /// # Errors
  ///
  /// Returns an error when the nodes do not match the count and version the header names.
  pub fn write(&self, nodes: &LevelAiNodes, writer: &mut ChunkWriter) -> XrfResult {
    if nodes.get_count() != self.header.count as usize || nodes.get_version() as u32 != self.header.version {
      return Err(XrfError::invalid(format!(
        "Level AI-map header names {} nodes of version {}, but {} nodes of version {} are written",
        self.header.count,
        self.header.version,
        nodes.get_count(),
        nodes.get_version() as u32
      )));
    }

    writer.write_xr(&self.header)?;
    nodes.write(writer)
  }

  fn open(path: &Path) -> XrfResult<File> {
    open_file(path, "Level AI-map file was not read")
  }
}
