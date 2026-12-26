use crate::{LevelGeomBuffers, LevelVisualsChunk};

/// Geometry of a floor and the visuals drawing it.
pub struct LevelFloor {
  pub buffers: LevelGeomBuffers,
  /// One drawable visual per tile, in tile order, then the hierarchy visual over all of them.
  pub visuals: LevelVisualsChunk,
}
