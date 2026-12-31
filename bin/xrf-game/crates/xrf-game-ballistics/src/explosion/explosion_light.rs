use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

/// Light of an explosion, which fades out over `time`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct ExplosionLight {
  /// Red, green and blue of the light. Values above 1 are brighter than white.
  #[field(min = 0)]
  pub color: Vec3,
  /// Range of the light.
  #[field(above = 0, unit = "metres")]
  pub range: f32,
  /// Time the light takes to fade.
  #[field(above = 0, unit = "seconds")]
  pub time: f32,
}
