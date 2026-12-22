use xrf_math::glam::Vec3;

/// What throws a body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blow {
  /// How it changes the velocity of the whole body, in m/s.
  pub change: Vec3,
  /// The part of the ragdoll struck, about which the body turns; `None` for a blow on the whole of it.
  pub struck: Option<usize>,
}
