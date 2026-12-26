use xrf_math::glam::Vec3;

/// Blow that throws a body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blow {
  /// Velocity change of the whole body in m/s.
  pub change: Vec3,
  /// Ragdoll part struck, about which the body turns; `None` for a blow on the whole body.
  pub struck: Option<usize>,
}
