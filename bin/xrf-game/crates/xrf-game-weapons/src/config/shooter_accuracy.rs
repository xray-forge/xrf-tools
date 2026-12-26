use serde::Serialize;
use xrf_game_config::ConfigReader;

/// Player's own dispersion from `[actor]`, as X-Ray's `CActor::Load` reads it. Angles are in radians. The default adds
/// no dispersion.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ShooterAccuracy {
  /// Base dispersion (`disp_base`, read in degrees).
  pub base: f32,
  /// Dispersion while aiming down the sights (`disp_aim`, read in degrees).
  pub aim: f32,
  /// Factor of speed (`disp_vel_factor`).
  pub velocity_factor: f32,
  /// Factor of moving fast (`disp_accel_factor`).
  pub acceleration_factor: f32,
  /// Factor of crouching (`disp_crouch_factor`).
  pub crouch_factor: f32,
  /// Factor of crouching without moving fast (`disp_crouch_no_acc_factor`).
  pub crouch_still_factor: f32,
}

impl ShooterAccuracy {
  /// Reads the accuracy from `[actor]`. Every key is required, as in `CActor::Load`.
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
