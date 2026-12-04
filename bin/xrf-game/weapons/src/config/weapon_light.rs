use xrf_math::glam::Vec3;

/// The flash a shot lights, as `CShootingObject::LoadLights` reads it: a colour and range each varied at random by up
/// to their spread, fading out over its time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponLight {
  /// `light_color`, `light_range` in metres.
  pub color: Vec3,
  pub range: f32,
  /// How far each colour channel and the range may stray from the base (`light_var_color`, `light_var_range`).
  pub color_spread: f32,
  pub range_spread: f32,
  /// Seconds it fades over (`light_time`).
  pub time: f32,
}
