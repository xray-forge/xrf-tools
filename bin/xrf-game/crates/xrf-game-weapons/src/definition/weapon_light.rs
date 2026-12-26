use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

/// Flash of a shot. Its colour and range vary at random, and it fades out over `time`. xray16:
/// `CShootingObject::LoadLights`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponLight {
  /// Red, green and blue of the flash. Values above 1 are brighter than white.
  #[field(min = 0)]
  pub color: Vec3,
  /// Range of the flash.
  #[field(min = 0, unit = "metres")]
  pub range: f32,
  /// Greatest random change of each colour.
  #[field(default = 0.0, min = 0)]
  pub color_spread: f32,
  /// Greatest random change of the range.
  #[field(default = 0.0, min = 0, unit = "metres")]
  pub range_spread: f32,
  /// Time the flash takes to fade.
  #[field(min = 0, unit = "seconds")]
  pub time: f32,
}
