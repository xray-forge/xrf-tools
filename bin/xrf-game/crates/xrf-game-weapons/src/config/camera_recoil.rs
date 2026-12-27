use serde::Serialize;
use xrf_game_serialization::StateSerialize;

use crate::definition::weapon_recoil_definition::WeaponRecoilDefinition;
use crate::definition::weapon_zoom_recoil_definition::WeaponZoomRecoilDefinition;

/// Camera recoil of a firearm, from the hip or while aiming, as X-Ray's `CameraRecoil`. Every angle is in radians.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize, Serialize)]
pub struct CameraRecoil {
  /// Speed the climb relaxes at while returning, in radians a second.
  pub relax_speed: f32,
  /// Climb of a shot, and the climb added for each later shot of a pull.
  pub dispersion: f32,
  pub dispersion_increment: f32,
  /// Share of a shot's climb always taken. The rest is drawn either way.
  pub dispersion_fraction: f32,
  /// Limits of the climb and of the swing.
  pub max_vertical: f32,
  pub max_horizontal: f32,
  /// Swing a shot draws either way at the greatest climb.
  pub step_horizontal: f32,
  /// Whether the view relaxes back after the shots. Otherwise it stays where it climbed.
  pub is_returning: bool,
}

impl Default for CameraRecoil {
  /// Creates the recoil of X-Ray's `CameraRecoil` constructor, which climbs next to nothing.
  fn default() -> Self {
    Self {
      relax_speed: Self::LEAST_RELAX_SPEED,
      dispersion: Self::LEAST_ANGLE,
      dispersion_increment: 0.0,
      dispersion_fraction: 1.0,
      max_vertical: Self::LEAST_ANGLE,
      max_horizontal: Self::LEAST_ANGLE,
      step_horizontal: 0.0,
      is_returning: false,
    }
  }
}

impl CameraRecoil {
  /// Least value of a limit (X-Ray's `EPS`), and least relax speed (`EPS_L`).
  pub(crate) const LEAST_ANGLE: f32 = 0.000_01;
  const LEAST_RELAX_SPEED: f32 = 0.001;

  /// Creates the hip recoil of a weapon from its definition.
  pub fn of_definition(recoil: &WeaponRecoilDefinition) -> Self {
    Self {
      relax_speed: recoil.relax_speed.to_radians().max(Self::LEAST_RELAX_SPEED),
      dispersion: recoil.dispersion.to_radians(),
      dispersion_increment: recoil.dispersion_increment.to_radians(),
      dispersion_fraction: recoil.dispersion_fraction,
      max_vertical: recoil.max_vertical.to_radians().max(Self::LEAST_ANGLE),
      max_horizontal: recoil.max_horizontal.to_radians().max(Self::LEAST_ANGLE),
      step_horizontal: recoil.step_horizontal.to_radians(),
      is_returning: recoil.is_returning,
    }
  }

  /// Returns this recoil with the values that `zoom` gives for aiming.
  #[must_use]
  pub fn with_zoom(&self, zoom: &WeaponZoomRecoilDefinition) -> Self {
    let angle = |degrees: Option<f32>, hip: f32| degrees.map_or(hip, f32::to_radians);

    Self {
      relax_speed: angle(zoom.relax_speed, self.relax_speed).max(Self::LEAST_RELAX_SPEED),
      dispersion: angle(zoom.dispersion, self.dispersion),
      dispersion_increment: angle(zoom.dispersion_increment, self.dispersion_increment),
      dispersion_fraction: zoom.dispersion_fraction.unwrap_or(self.dispersion_fraction),
      max_vertical: angle(zoom.max_vertical, self.max_vertical).max(Self::LEAST_ANGLE),
      max_horizontal: angle(zoom.max_horizontal, self.max_horizontal).max(Self::LEAST_ANGLE),
      step_horizontal: angle(zoom.step_horizontal, self.step_horizontal),
      is_returning: self.is_returning,
    }
  }
}
