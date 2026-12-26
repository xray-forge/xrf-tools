use crate::geometry::split::geometry_splits::GeometrySplits;
use crate::light::bake::light_bake_result::LightBakeResult;

/// Result of [`crate::light::bake::light_baker::LightBaker::bake`]: the light, and the splits with each chart cut into
/// a split of its own.
pub(crate) struct LightBaked {
  pub(crate) splits: GeometrySplits,
  pub(crate) light: LightBakeResult,
}
