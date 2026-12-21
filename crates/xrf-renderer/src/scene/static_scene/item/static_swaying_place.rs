use xrf_math::glam::Vec4;

/// A place that sways, which a light's shadow looks for in its range.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSwayingPlace {
  /// Its bounding sphere in the world.
  pub sphere: Vec4,
  /// How far it reaches from its foot, weighted by its rigidity and scaled by its place.
  pub reach: f32,
}
