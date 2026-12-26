use serde::{Deserialize, Serialize};
use xrf_engine_target::XrayEngine;

use crate::section::EnvironmentSection;
use crate::section::key::EnvironmentValue;
use crate::weather::weather_key::WeatherKey;
use crate::weather::weather_keyframe::WeatherKeyframe;

/// Metres a second for one unit of the extended engine's `wind_velocity`.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const WEATHER_EXTENDED_WIND_SPEED: f32 = 0.02;

/// One keyframe as the engine holds it after `CEnvDescriptor::load`: angles in radians, the clouds' colour scaled by
/// its multiplier, the sun's direction computed, and a default for every key the section leaves out.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherDescriptor {
  /// Seconds since midnight, `exec_time`.
  pub time: u32,
  pub sky_texture: String,
  /// `sky_texture` with `#small`, the irradiance cube bound beside it.
  pub sky_texture_env: String,
  pub sky_color: [f32; 3],
  /// Radians.
  pub sky_rotation: f32,
  pub clouds_texture: String,
  /// The colour scaled by half the fifth component, the alpha as written.
  pub clouds_color: [f32; 4],
  /// Radians.
  pub clouds_rotation: f32,
  pub far_plane: f32,
  pub fog_color: [f32; 3],
  pub fog_density: f32,
  pub fog_distance: f32,
  /// Clamped to 0 to 1.
  pub rain_density: f32,
  pub rain_color: [f32; 3],
  /// Metres a second.
  pub wind_speed: f32,
  /// Radians.
  pub wind_direction: f32,
  pub hemi_color: [f32; 4],
  pub sun_color: [f32; 3],
  pub ambient_color: [f32; 3],
  /// The ambient's section, if the keyframe names one.
  pub ambient: Option<String>,
  /// The lens flare's section, if the keyframe names one.
  pub sun: Option<String>,
  /// The sun's direction from the keyframe's angles; `None` on the extended engine where the keyframe writes none.
  pub sun_direction: Option<[f32; 3]>,
  /// Whether the vanilla engine reads the sun from `sun_dir` instead of the two angles, which clears the descriptor's
  /// `use_dynamic_sun_dir`.
  ///
  /// Only the weather editor's save reads that flag. The mixer follows `openxray.ltx`'s `dynamic_sun_dir` whatever the
  /// keyframes write.
  pub is_sun_fixed: bool,
  /// Radians by which the vanilla engine turns its astronomical sun.
  pub sun_azimuth: f32,
  pub sun_shafts_intensity: f32,
  pub water_intensity: f32,
  pub tree_amplitude: f32,
  pub tree_speed: f32,
  pub tree_rotation: f32,
  pub tree_wave: [f32; 3],
  /// The collection's section, if the keyframe names one.
  pub thunderbolt_collection: Option<String>,
  /// Seconds, zero without a collection.
  pub thunderbolt_period: f32,
  /// Seconds, zero without a collection.
  pub thunderbolt_duration: f32,
  pub hemi_vibrance: f32,
  pub hemi_contrast: f32,
  pub wet_surface_factor: f32,
  pub volumetric_intensity_factor: f32,
  pub volumetric_distance_factor: f32,
  pub bloom_threshold: f32,
  pub bloom_exposure: f32,
  pub bloom_sky_intensity: f32,
}

impl WeatherDescriptor {
  /// Suffix a sky's reference takes to name its irradiance cube.
  pub const ENVIRONMENT_SUFFIX: &'static str = "#small";

  /// Creates the keyframe as the engine loads it.
  pub fn new(keyframe: &WeatherKeyframe, engine: XrayEngine) -> Self {
    let section: &EnvironmentSection<WeatherKey> = &keyframe.section;
    let number = |key: WeatherKey| section.get_number(key, engine);
    let text = |key: WeatherKey| section.get_text(key, engine).to_owned();
    let named = |key: WeatherKey| {
      Some(section.get_text(key, engine))
        .filter(|it| !it.is_empty())
        .map(str::to_owned)
    };

    let sky_texture: String = text(WeatherKey::SkyTexture);
    let sky_rotation: f32 = number(WeatherKey::SkyRotation).to_radians();
    let [red, green, blue, alpha, multiplier] = Self::read_clouds_color(section, engine);
    let thunderbolt_collection: Option<String> = named(WeatherKey::ThunderboltCollection);
    let bolt = |key: WeatherKey| {
      if thunderbolt_collection.is_some() {
        number(key)
      } else {
        0.0
      }
    };
    let TreeSway {
      speed: tree_speed,
      rotation: tree_rotation,
      wave: tree_wave,
    } = Self::read_tree_sway(section, engine);

    Self {
      ambient: named(WeatherKey::Ambient),
      ambient_color: section.get_vector(WeatherKey::AmbientColor, engine),
      bloom_exposure: number(WeatherKey::BloomExposure),
      bloom_sky_intensity: number(WeatherKey::BloomSkyIntensity),
      bloom_threshold: number(WeatherKey::BloomThreshold),
      // `clouds_color.mul(.5f * multiplier)` with the alpha kept. Four components leave the multiplier at zero, and so
      // no colour.
      clouds_color: [
        red * 0.5 * multiplier,
        green * 0.5 * multiplier,
        blue * 0.5 * multiplier,
        alpha,
      ],
      clouds_rotation: if section.has(WeatherKey::CloudsRotation) && engine == XrayEngine::Vanilla {
        number(WeatherKey::CloudsRotation).to_radians()
      } else {
        sky_rotation
      },
      clouds_texture: text(WeatherKey::CloudsTexture),
      far_plane: number(WeatherKey::FarPlane),
      fog_color: section.get_vector(WeatherKey::FogColor, engine),
      fog_density: number(WeatherKey::FogDensity),
      fog_distance: number(WeatherKey::FogDistance),
      hemi_color: Self::read_hemi_color(section, engine),
      hemi_contrast: number(WeatherKey::HemiContrast),
      hemi_vibrance: number(WeatherKey::HemiVibrance),
      is_sun_fixed: engine == XrayEngine::Vanilla && section.has(WeatherKey::SunDir),
      rain_color: section.get_vector(WeatherKey::RainColor, engine),
      rain_density: number(WeatherKey::RainDensity).clamp(0.0, 1.0),
      sky_color: section.get_vector(WeatherKey::SkyColor, engine),
      sky_rotation,
      sky_texture_env: format!("{sky_texture}{}", Self::ENVIRONMENT_SUFFIX),
      sky_texture,
      sun: named(WeatherKey::Sun),
      sun_azimuth: number(WeatherKey::SunAzimuth).clamp(0.0, 360.0).to_radians(),
      sun_color: section.get_vector(WeatherKey::SunColor, engine),
      sun_direction: Self::read_sun_direction(section, engine),
      sun_shafts_intensity: number(WeatherKey::SunShaftsIntensity),
      thunderbolt_duration: bolt(WeatherKey::ThunderboltDuration),
      thunderbolt_period: bolt(WeatherKey::ThunderboltPeriod),
      thunderbolt_collection,
      time: keyframe.time.map_or(0, |time| time.get_seconds()),
      tree_amplitude: Self::read_tree_amplitude(section, engine),
      tree_rotation,
      tree_speed,
      tree_wave,
      volumetric_distance_factor: number(WeatherKey::VolumetricDistanceFactor),
      volumetric_intensity_factor: number(WeatherKey::VolumetricIntensityFactor),
      water_intensity: number(WeatherKey::WaterIntensity),
      wet_surface_factor: number(WeatherKey::WetSurfaceFactor),
      wind_direction: number(WeatherKey::WindDirection).to_radians(),
      wind_speed: Self::read_wind_speed(section, engine),
    }
  }

  /// Returns the direction of a heading and a pitch in radians, as `Fvector::setHP(h, p)` does.
  pub fn direction_of(heading: f32, pitch: f32) -> [f32; 3] {
    [-pitch.cos() * heading.sin(), pitch.sin(), pitch.cos() * heading.cos()]
  }

  /// Reads the clouds' colour and its multiplier. The engine uses `sscanf` over the constructed `(1, 1, 1, 1)` and a
  /// zero multiplier, so a missing component keeps those instead of the zero `r_fvector` would give it.
  fn read_clouds_color(section: &EnvironmentSection<WeatherKey>, engine: XrayEngine) -> [f32; 5] {
    let defaults: EnvironmentSection<WeatherKey> = EnvironmentSection::new("", "");
    let constructed: [f32; 5] = defaults.get_vector(WeatherKey::CloudsColor, engine);
    let written: &[f32] = section
      .get(WeatherKey::CloudsColor)
      .and_then(EnvironmentValue::as_vector)
      .unwrap_or(&[]);

    std::array::from_fn(|index| written.get(index).copied().unwrap_or(constructed[index]))
  }

  /// Reads `hemisphere_color`, or `hemi_color` where only that is written, on the vanilla engine alone.
  fn read_hemi_color(section: &EnvironmentSection<WeatherKey>, engine: XrayEngine) -> [f32; 4] {
    if engine == XrayEngine::Vanilla && !section.has(WeatherKey::HemisphereColor) && section.has(WeatherKey::HemiColor)
    {
      section.get_vector(WeatherKey::HemiColor, engine)
    } else {
      section.get_vector(WeatherKey::HemisphereColor, engine)
    }
  }

  /// Reads the sun's direction, `setHP(altitude, longitude)`, from `sun_dir` as longitude then altitude, or from the
  /// two keys. The engine's names are swapped: the altitude is the heading.
  ///
  /// The extended engine reads none of these keys and uses its sun table. A game may lack that table, so keys that are
  /// written are still read, as the vanilla engine reads them.
  fn read_sun_direction(section: &EnvironmentSection<WeatherKey>, engine: XrayEngine) -> Option<[f32; 3]> {
    let is_written: bool = [WeatherKey::SunDir, WeatherKey::SunAltitude, WeatherKey::SunLongitude]
      .into_iter()
      .any(|key| section.has(key));

    if engine != XrayEngine::Vanilla && !is_written {
      return None;
    }

    let engine: XrayEngine = XrayEngine::Vanilla;

    let (longitude, altitude): (f32, f32) = if section.has(WeatherKey::SunDir) {
      let [longitude, altitude] = section.get_vector::<2>(WeatherKey::SunDir, engine);

      (longitude, altitude)
    } else {
      (
        section.get_number(WeatherKey::SunLongitude, engine),
        section.get_number(WeatherKey::SunAltitude, engine),
      )
    };

    Some(Self::direction_of(altitude.to_radians(), longitude.to_radians()))
  }

  /// Returns the wind's speed in metres a second.
  ///
  /// The vanilla engine's configs write that unit, and its rain leans furthest at 20 (`drop_max_wind_vel`). The
  /// extended engine's strongest wind is 1000, which is taken as the same 20.
  fn read_wind_speed(section: &EnvironmentSection<WeatherKey>, engine: XrayEngine) -> f32 {
    let velocity: f32 = section.get_number(WeatherKey::WindVelocity, engine);

    match engine {
      XrayEngine::Vanilla => velocity,
      XrayEngine::Extended => velocity * WEATHER_EXTENDED_WIND_SPEED,
    }
  }

  /// Reads the trees' sway speed, rotation and wave. The extended engine reads none of them and uses the vanilla
  /// engine's defaults, taken here from an empty section.
  fn read_tree_sway(section: &EnvironmentSection<WeatherKey>, engine: XrayEngine) -> TreeSway {
    let defaults: EnvironmentSection<WeatherKey> = EnvironmentSection::new("", "");
    let (section, engine) = match engine {
      XrayEngine::Vanilla => (section, engine),
      XrayEngine::Extended => (&defaults, XrayEngine::Vanilla),
    };

    TreeSway {
      speed: section.get_number(WeatherKey::TreesSpeed, engine),
      rotation: section.get_number(WeatherKey::TreesRotation, engine),
      wave: section.get_vector(WeatherKey::TreesWave, engine),
    }
  }

  /// Reads the trees' sway amplitude. The vanilla engine reads Lost Alpha's `trees_amplitude` before Call of
  /// Chernobyl's `tree_amplitude_intensity`.
  fn read_tree_amplitude(section: &EnvironmentSection<WeatherKey>, engine: XrayEngine) -> f32 {
    if engine == XrayEngine::Vanilla && section.has(WeatherKey::TreesAmplitude) {
      section.get_number(WeatherKey::TreesAmplitude, engine)
    } else {
      section.get_number(WeatherKey::TreeAmplitudeIntensity, engine)
    }
  }
}

/// A keyframe's tree sway: speed, rotation and wave.
struct TreeSway {
  speed: f32,
  rotation: f32,
  wave: [f32; 3],
}
