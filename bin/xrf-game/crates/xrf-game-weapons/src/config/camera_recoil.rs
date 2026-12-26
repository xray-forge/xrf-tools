use serde::Serialize;
use xrf_game_archive::Archived;

use crate::definition::weapon_recoil_definition::WeaponRecoilDefinition;
use crate::definition::weapon_zoom_recoil_definition::WeaponZoomRecoilDefinition;

/// How a firearm's shots climb and swing the player's view, from the hip or while aiming, as X-Ray's `CameraRecoil`.
/// Every angle is in radians.
#[derive(Clone, Copy, Debug, PartialEq, Archived, Serialize)]
pub struct CameraRecoil {
  /// Radians a second the climb relaxes by while returning.
  pub relax_speed: f32,
  /// A shot's climb, and how much more each later shot of a pull climbs.
  pub dispersion: f32,
  pub dispersion_increment: f32,
  /// The share of a shot's climb always taken, the rest drawn either way.
  pub dispersion_fraction: f32,
  /// Most it climbs and swings.
  pub max_vertical: f32,
  pub max_horizontal: f32,
  /// The swing a shot draws either way at the most climb.
  pub step_horizontal: f32,
  /// Whether the view relaxes back down after the shots; otherwise it stays where it climbed.
  pub is_returning: bool,
}

impl Default for CameraRecoil {
  /// `CameraRecoil`'s constructor: climbing next to nothing.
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
  /// X-Ray's `EPS`, the least a limit may be, and `EPS_L`, the least relax speed.
  pub(crate) const LEAST_ANGLE: f32 = 0.000_01;
  const LEAST_RELAX_SPEED: f32 = 0.001;

  /// The recoil from the hip of a weapon defined by `recoil`.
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

  /// This recoil down the sights, with what `zoom` gives in place of its own.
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
