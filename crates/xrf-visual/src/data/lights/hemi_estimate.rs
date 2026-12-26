use crate::data::lights::hemi_cube::HemiCube;

/// Hemisphere lighting of a dynamic object standing still, as `CROS_impl` settles on it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HemiEstimate {
  pub cube: HemiCube,
  /// Scalar sky share, `hemi_value`: the open share of the sampled sky times `ps_r2_dhemi_sky_scale`, plus the lights
  /// where the estimate counts them.
  ///
  /// A forward-drawn model takes it as `L_material.x`.
  pub sky: f32,
}
