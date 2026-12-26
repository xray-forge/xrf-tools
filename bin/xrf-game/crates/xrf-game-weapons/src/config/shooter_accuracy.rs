use serde::Serialize;
use xrf_game_config::ConfigReader;

/// The player's own dispersion as `[actor]` gives it, `CActor::Load`: the base and aiming in radians, and the factors
/// of speed, of moving fast and of crouching still or moving. The default adds no dispersion of its own.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ShooterAccuracy {
  /// `disp_base`, read in degrees.
  pub base: f32,
  /// What aiming down the sights holds it to (`disp_aim`, read in degrees).
  pub aim: f32,
  /// `disp_vel_factor`.
  pub velocity_factor: f32,
  /// `disp_accel_factor`.
  pub acceleration_factor: f32,
  /// `disp_crouch_factor`.
  pub crouch_factor: f32,
  /// `disp_crouch_no_acc_factor`.
  pub crouch_still_factor: f32,
}

impl ShooterAccuracy {
  /// Reads `[actor]` as `CActor::Load` does, every key required.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    Self {
      base: section.require_or::<f32>("disp_base", 0.0).to_radians(),
      aim: section.require_or::<f32>("disp_aim", 0.0).to_radians(),
      velocity_factor: section.require_or("disp_vel_factor", 0.0),
      acceleration_factor: section.require_or("disp_accel_factor", 0.0),
      crouch_factor: section.require_or("disp_crouch_factor", 0.0),
      crouch_still_factor: section.require_or("disp_crouch_no_acc_factor", 0.0),
    }
  }
}
