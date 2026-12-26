use xrf_math::glam::Vec4;

/// Place that sways in the wind, checked against each shadowed light's range.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSwayingPlace {
  /// World bounding sphere.
  pub sphere: Vec4,
  /// Farthest reach from its foot, weighted by rigidity and scaled by the place.
  pub reach: f32,
}
