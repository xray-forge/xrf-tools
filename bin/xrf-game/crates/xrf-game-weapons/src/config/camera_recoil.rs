use xrf_game_config::ConfigReader;
use xrf_game_objects::{StateDigest, StateHasher};

/// How a firearm's shots climb and swing the player's view, `CameraRecoil` as `CWeapon::Load` and `LoadFireParams` read
/// it from the `cam_*` keys, or the `zoom_cam_*` ones while aiming. Every angle is in radians, read in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraRecoil {
  /// Radians a second the climb relaxes by while returning (`cam_relax_speed`).
  pub relax_speed: f32,
  /// A shot's climb (`cam_dispersion`), and how much more each later shot of a pull climbs (`cam_dispersion_inc`).
  pub dispersion: f32,
  pub dispersion_increment: f32,
  /// The share of a shot's climb always taken, the rest drawn either way (`cam_dispersion_frac`, else 0.7).
  pub dispersion_fraction: f32,
  /// Most it climbs and swings (`cam_max_angle`, `cam_max_angle_horz`).
  pub max_vertical: f32,
  pub max_horizontal: f32,
  /// The swing a shot draws either way at the most climb (`cam_step_angle_horz`).
  pub step_horizontal: f32,
  /// Whether the view relaxes back down after the shots (`cam_return`, else yes); otherwise it stays where it climbed.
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

  /// The hip recoil, as `CWeapon::Load` reads it; keys it reads unconditionally are issues when missing.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    Self {
      relax_speed: Self::read_least(section, "cam_relax_speed", Self::LEAST_RELAX_SPEED),
      dispersion: section.require_or::<f32>("cam_dispersion", 0.0).to_radians(),
      dispersion_increment: section.read_or::<f32>("cam_dispersion_inc", 0.0).to_radians(),
      dispersion_fraction: section.read_or::<f32>("cam_dispersion_frac", 0.7).abs(),
      max_vertical: Self::read_least(section, "cam_max_angle", Self::LEAST_ANGLE),
      max_horizontal: Self::read_least(section, "cam_max_angle_horz", Self::LEAST_ANGLE),
      step_horizontal: section.require_or::<f32>("cam_step_angle_horz", 0.0).to_radians(),
      is_returning: section.read_or::<u32>("cam_return", 1) == 1,
    }
  }

  /// The aiming recoil: each `zoom_cam_*` key the section gives in place of this one's value.
  pub fn read_zoom(&self, section: &mut ConfigReader<'_, '_>) -> Self {
    let dispersion_fraction: f32 = section
      .read::<f32>("zoom_cam_dispersion_frac")
      .map_or(self.dispersion_fraction, f32::abs);
    let mut angle = |key: &str, fallback: f32| section.read::<f32>(key).map_or(fallback, f32::to_radians);

    Self {
      relax_speed: angle("zoom_cam_relax_speed", self.relax_speed)
        .abs()
        .max(Self::LEAST_RELAX_SPEED),
      dispersion: angle("zoom_cam_dispersion", self.dispersion),
      dispersion_increment: angle("zoom_cam_dispersion_inc", self.dispersion_increment),
      dispersion_fraction,
      max_vertical: angle("zoom_cam_max_angle", self.max_vertical)
        .abs()
        .max(Self::LEAST_ANGLE),
      max_horizontal: angle("zoom_cam_max_angle_horz", self.max_horizontal)
        .abs()
        .max(Self::LEAST_ANGLE),
      step_horizontal: angle("zoom_cam_step_angle_horz", self.step_horizontal),
      is_returning: self.is_returning,
    }
  }

  /// The magnitude of required angle `key`, at least `least` as X-Ray raises a zero one.
  fn read_least(section: &mut ConfigReader<'_, '_>, key: &str, least: f32) -> f32 {
    section.require_or::<f32>(key, 0.0).to_radians().abs().max(least)
  }
}

impl StateDigest for CameraRecoil {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      relax_speed,
      dispersion,
      dispersion_increment,
      dispersion_fraction,
      max_vertical,
      max_horizontal,
      step_horizontal,
      is_returning,
    } = self;

    relax_speed.digest(hasher);
    dispersion.digest(hasher);
    dispersion_increment.digest(hasher);
    dispersion_fraction.digest(hasher);
    max_vertical.digest(hasher);
    max_horizontal.digest(hasher);
    step_horizontal.digest(hasher);
    is_returning.digest(hasher);
  }
}
