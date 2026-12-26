use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

/// The flash a shot lights: a colour and a range, each varied at random, fading out over its time. xray16:
/// `CShootingObject::LoadLights`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponLight {
  /// Its red, green and blue; past 1 it is brighter than white.
  #[field(min = 0)]
  pub color: Vec3,
  /// How far it reaches.
  #[field(min = 0, unit = "metres")]
  pub range: f32,
  /// How far each of its colours may stray.
  #[field(default = 0.0, min = 0)]
  pub color_spread: f32,
  /// How far its range may stray.
  #[field(default = 0.0, min = 0, unit = "metres")]
  pub range_spread: f32,
  /// How long it fades.
  #[field(min = 0, unit = "seconds")]
  pub time: f32,
}
