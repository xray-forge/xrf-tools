use xrf_math::glam::Vec3;

/// Returns the luminance of a linear colour with Rec. 709 weights, as `luminance` in `common/luminance.wgsl` does.
pub fn luminance(colour: Vec3) -> f32 {
  xrf_math::luminance(colour.to_array())
}
