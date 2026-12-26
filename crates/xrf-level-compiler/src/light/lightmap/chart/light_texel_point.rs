use xrf_math::glam::Vec3;

/// Point a lightmap texel is lit at.
///
/// Its shadow rays skip `face`, the mesh face it lies on. `is_edge` marks a point from the walk along a face's edge
/// instead of a jitter sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightTexelPoint {
  pub(crate) texel: u32,
  pub(crate) face: u32,
  pub(crate) point: Vec3,
  pub(crate) normal: Vec3,
  pub(crate) is_edge: bool,
}
