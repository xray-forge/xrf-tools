use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader};
use xrf_error::XrfResult;
use xrf_fs::{File, open_file};

use crate::level::dynamic_lights::level_dynamic_lights_chunk::LevelDynamicLightsChunk;
use crate::level::glows::level_glow::LevelGlow;
use crate::level::glows::level_glows_chunk::LevelGlowsChunk;
use crate::level::level_header_chunk::LevelHeaderChunk;
use crate::level::portals::level_portal::LevelPortal;
use crate::level::portals::level_portals_chunk::LevelPortalsChunk;
use crate::level::sectors::level_sector::LevelSector;
use crate::level::sectors::level_sectors_chunk::LevelSectorsChunk;
use crate::level::shaders::level_shaders_chunk::LevelShadersChunk;
use crate::level::visuals::level_visuals_chunk::LevelVisualsChunk;

/// Compiled `level` file, the render bundle of a level.
///
/// Root chunks by id:
/// - 1: header
/// - 2: shaders
/// - 3: visuals
/// - 4: portals
/// - 6: dynamic lights
/// - 7: glows
/// - 8: sectors
///
/// The buffers the visuals draw from (chunks 9 to 11) are in `level.geom`, read by [`crate::LevelGeomFile`]. The
/// visuals run is read separately, through the `read_visuals_*` functions.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelFile {
  pub header: LevelHeaderChunk,
  /// Shader table. The engine refuses a level without it (`Level doesn't builded correctly.`, `r2_loader.cpp`), which
  /// is reported here as `None` rather than as an error.
  pub shaders: Option<LevelShadersChunk>,
  /// Sectors the renderer culls by, absent for a level built without them.
  pub sectors: Option<LevelSectorsChunk>,
  /// Portals connecting the sectors.
  pub portals: Option<LevelPortalsChunk>,
  /// Static lights the renderer loads, one of which may be the level's sun.
  pub lights: Option<LevelDynamicLightsChunk>,
  /// Light flares the static-lighting renderer draws, present in every shipped level.
  pub glows: Option<LevelGlowsChunk>,
}

impl LevelFile {
  /// File name of the render bundle in a level's directory.
  pub const FILE_NAME: &'static str = "level";

  /// Returns the glows, empty for a level built without them.
  pub fn get_glows(&self) -> &[LevelGlow] {
    self.glows.as_ref().map_or(&[], |chunk| &chunk.glows)
  }

  /// Returns the sectors, empty for a level built without them.
  pub fn get_sectors(&self) -> &[LevelSector] {
    self.sectors.as_ref().map_or(&[], |chunk| &chunk.sectors)
  }

  /// Returns the portals, empty for a level built without them.
  pub fn get_portals(&self) -> &[LevelPortal] {
    self.portals.as_ref().map_or(&[], |chunk| &chunk.portals)
  }

  /// Reads the bundle, without its visuals, from a path.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Level file was not read")?)
  }

  /// Reads the bundle, without its visuals, from an open file.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads the bundle, without its visuals, from bytes in memory.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads the bundle, without its visuals, from a chunk reader over any data source.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    Self::read_from_chunks(&chunks)
  }

  /// Reads every visual of a level from its path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or a visual cannot be read.
  pub fn read_visuals_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Option<LevelVisualsChunk>> {
    Self::read_visuals_from_file(open_file(path, "Level file was not read")?)
  }

  /// Reads every visual of a level from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file or a visual cannot be read.
  pub fn read_visuals_from_file(file: File) -> XrfResult<Option<LevelVisualsChunk>> {
    Self::read_visuals_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads every visual of a level from bytes in memory.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a level, or a visual cannot be read.
  pub fn read_visuals_from_bytes(bytes: Vec<u8>) -> XrfResult<Option<LevelVisualsChunk>> {
    Self::read_visuals_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads every visual of a level from a chunk reader over any data source.
  ///
  /// # Errors
  ///
  /// Returns an error when the source or a visual cannot be read.
  pub fn read_visuals_from_chunk<D: ChunkDataSource>(
    reader: &mut ChunkReader<D>,
  ) -> XrfResult<Option<LevelVisualsChunk>> {
    Self::read_visuals_from_chunks(&reader.read_children()?)
  }

  /// Reads every visual of a level from its root chunks.
  ///
  /// # Errors
  ///
  /// Returns an error when a visual cannot be read.
  pub fn read_visuals_from_chunks<D: ChunkDataSource>(
    chunks: &[ChunkReader<D>],
  ) -> XrfResult<Option<LevelVisualsChunk>> {
    ChunkReader::read_optional_by_id(chunks, LevelVisualsChunk::CHUNK_ID, LevelVisualsChunk::read_from_chunk)
  }

  /// Reads the bundle, without its visuals, from its root chunks.
  pub fn read_from_chunks<D: ChunkDataSource>(chunks: &[ChunkReader<D>]) -> XrfResult<Self> {
    Ok(Self {
      header: ChunkReader::find_required_by_id(chunks, LevelHeaderChunk::CHUNK_ID)?.read_xr()?,
      glows: ChunkReader::read_optional_by_id(chunks, LevelGlowsChunk::CHUNK_ID, LevelGlowsChunk::read_from_chunk)?,
      lights: ChunkReader::read_optional_by_id(
        chunks,
        LevelDynamicLightsChunk::CHUNK_ID,
        LevelDynamicLightsChunk::read_from_chunk,
      )?,
      portals: ChunkReader::read_optional_by_id(
        chunks,
        LevelPortalsChunk::CHUNK_ID,
        LevelPortalsChunk::read_from_chunk,
      )?,
      sectors: ChunkReader::read_optional_by_id(
        chunks,
        LevelSectorsChunk::CHUNK_ID,
        LevelSectorsChunk::read_from_chunk,
      )?,
      shaders: ChunkReader::read_optional_xr_by_id(chunks, LevelShadersChunk::CHUNK_ID)?,
    })
  }
}
