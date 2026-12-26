use xrf_math::glam::Vec3;

/// One edge of the view: a start and a direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct SunViewRay {
  pub origin: Vec3,
  /// Normalized direction.
  pub direction: Vec3,
}
