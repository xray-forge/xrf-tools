use xrf_math::glam::Vec3;

/// Loose item that falls, for drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameDrawBody {
  pub(crate) position: Vec3,
  /// Metres a second.
  pub(crate) velocity: Vec3,
}
