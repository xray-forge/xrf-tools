use crate::{LevelGeomBuffers, LevelVisualsChunk};

/// A floor's geometry and the visuals drawing it.
pub struct LevelFloor {
  pub buffers: LevelGeomBuffers,
  /// One drawable visual a tile, in the tiles' order, then the hierarchy a sector roots, reaching every one of them.
  pub visuals: LevelVisualsChunk,
}
