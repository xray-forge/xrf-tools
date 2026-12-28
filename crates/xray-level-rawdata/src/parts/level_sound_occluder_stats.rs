/// Counts of a sound occluder decompile, and the factors it could not match.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelSoundOccluderStats {
  pub polygons: usize,
  /// Occlusion factors that no game material has; their polygons take the material `default`.
  pub unmatched_factors: Vec<f32>,
}
