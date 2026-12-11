use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::parts::level_sound_occluder_stats::LevelSoundOccluderStats;

/// `level.som` decompiled.
pub struct LevelSoundOccluderDecompile {
  /// The occluder object, `None` where the file holds no polygon.
  pub object: Option<LevelDecompiledObject>,
  pub stats: LevelSoundOccluderStats,
}
