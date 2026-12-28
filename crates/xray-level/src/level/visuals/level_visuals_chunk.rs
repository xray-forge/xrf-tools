use xray_chunk::{ChunkDataSource, ChunkReader};
use xrf_error::XrfResult;

use crate::level::visuals::level_visual::LevelVisual;

/// Visuals of a compiled level, the `fsL_VISUALS` chunk.
#[derive(Debug)]
pub struct LevelVisualsChunk {
  pub visuals: Vec<LevelVisual>,
}

impl LevelVisualsChunk {
  /// `fsL_VISUALS` (`Common/LevelStructure.hpp`).
  pub const CHUNK_ID: u32 = 3;

  /// Reads every visual from a reader positioned at the visuals chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when any visual cannot be read, since skipping one would renumber every visual after it.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;
    let mut visuals: Vec<LevelVisual> = Vec::with_capacity(chunks.len());

    for mut chunk in chunks {
      visuals.push(LevelVisual::read_from_chunk::<D>(&mut chunk)?);
    }

    Ok(Self { visuals })
  }

  /// Returns the number of visuals that draw from the level's shared buffers.
  pub fn count_drawable(&self) -> usize {
    self.visuals.iter().filter(|it| it.is_drawable()).count()
  }

  /// Returns the number of visuals with a `level.geomx` fast path.
  pub fn count_fastpath(&self) -> usize {
    self.visuals.iter().filter(|it| it.fastpath.is_some()).count()
  }
}
