use xrf_engine_target::XrayEngine;
use xrf_environment::{ThunderboltSettings, ThunderboltSettingsKey};

/// Thunderbolt strike placement and scene lighting as `CEffect_Thunderbolt` loads them, angles in radians.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelThunderboltSettings {
  /// Minimum and maximum altitude above the horizon.
  pub altitude: [f32; 2],
  /// Spread either side of the heading opposite the sun.
  pub delta_longitude: f32,
  /// Minimum strike distance as a fraction of the far plane.
  pub min_distance: f32,
  /// Maximum tilt off the vertical.
  pub tilt: f32,
  /// Chance of an immediate second strike, clamped to `0..=1`.
  pub second_probability: f32,
  /// Share of the strike colour lighting the sky.
  pub sky_color: f32,
  pub sun_color: f32,
  pub fog_color: f32,
}

impl LevelThunderboltSettings {
  /// Loads the settings; a single altitude value sets both bounds.
  pub fn of(settings: &ThunderboltSettings, engine: XrayEngine) -> Self {
    let number = |key: ThunderboltSettingsKey| settings.get_number(key, engine);

    Self {
      altitude: ThunderboltSettingsKey::get_altitude(settings, engine).map(f32::to_radians),
      delta_longitude: number(ThunderboltSettingsKey::DeltaLongitude).to_radians(),
      fog_color: number(ThunderboltSettingsKey::FogColor),
      min_distance: number(ThunderboltSettingsKey::MinDistFactor).min(ThunderboltSettingsKey::MAX_DIST_FACTOR),
      second_probability: number(ThunderboltSettingsKey::SecondPropability).clamp(0.0, 1.0),
      sky_color: number(ThunderboltSettingsKey::SkyColor),
      sun_color: number(ThunderboltSettingsKey::SunColor),
      tilt: number(ThunderboltSettingsKey::Tilt).to_radians(),
    }
  }
}
