use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::parts::level_sound_occluder_stats::LevelSoundOccluderStats;

/// Decompiled `level.som`.
pub struct LevelSoundOccluderDecompile {
  /// Occluder object, `None` where the file holds no polygon.
  pub object: Option<LevelDecompiledObject>,
  pub stats: LevelSoundOccluderStats,
}
