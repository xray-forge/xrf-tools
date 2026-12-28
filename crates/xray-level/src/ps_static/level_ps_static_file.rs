use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};

use crate::ps_static::level_ps_static_placement::LevelPsStaticPlacement;

/// Particle effects placed in a level, `level.ps_static`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelPsStaticFile {
  pub version: u32,
  pub placements: Vec<LevelPsStaticPlacement>,
}

impl LevelPsStaticFile {
  /// File name of a level's placed particle effects, in its directory.
  pub const FILE_NAME: &'static str = "level.ps_static";

  /// Version of every shipped file, which added the game type word.
  pub const CURRENT_VERSION: u32 = 1;

  /// Reads the placements from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, or is not a placement list this reads.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Level static particles were not read")?)
  }

  /// Reads the placements from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or is not a placement list this reads.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads from bytes in memory.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a placement list this reads.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads from a chunk reader over any data source.
  ///
  /// The first chunk is a version only when it is exactly four bytes long, as the engine tells it; the file is version
  /// 0 otherwise.
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk does not hold exactly one placement.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let mut version: u32 = 0;
    let mut placements: Vec<LevelPsStaticPlacement> = Vec::new();

    for (index, mut chunk) in reader.read_children()?.into_iter().enumerate() {
      if index == 0 && chunk.read_bytes_remain() == size_of::<u32>() as u64 {
        version = chunk.read_u32()?;
        continue;
      }

      placements.push(LevelPsStaticPlacement::read::<D>(&mut chunk, version)?);
      chunk.ensure_read("Expect all data to be read from level static particle chunk")?;
    }

    Ok(Self { version, placements })
  }

  /// Writes the placements in the layout the engine reads.
  ///
  /// # Errors
  ///
  /// Returns an error when a placement has a game type word its version lacks, or lacks one its version needs.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut version: ChunkWriter = ChunkWriter::new();

    version.write_u32(self.version)?;
    version.flush_chunk_into(&mut writer.buffer, 0)?;

    for (index, placement) in self.placements.iter().enumerate() {
      if placement.game_types.is_some() != (self.version > 0) {
        return Err(XrfError::invalid(format!(
          "Level static particle {index} {} a game type word its version {} does not",
          if placement.game_types.is_some() {
            "carries"
          } else {
            "omits"
          },
          self.version
        )));
      }

      let mut entry: ChunkWriter = ChunkWriter::new();

      placement.write(&mut entry)?;
      entry.flush_chunk_into(&mut writer.buffer, index as u32 + 1)?;
    }

    Ok(())
  }
}

impl LevelPsStaticFile {
  /// Returns the number of placements restricted to some multiplayer modes, which single-player never plays.
  pub fn get_restricted_count(&self) -> usize {
    self
      .placements
      .iter()
      .filter(|placement| !placement.is_every_game_type())
      .count()
  }
}
