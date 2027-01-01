use xrf_math::EPS;
use xrf_math::glam::{Vec3, Vec4};

use crate::feature::lighting::model::render_light_scales::RenderLightScales;
use crate::feature::weather::render_sun_shafts::RenderSunShafts;
use crate::lighting::lamp::light_specular::get_light_specular;
use crate::lighting::luminance::luminance;
use crate::lighting::sun::sun_direction::get_renderer_sun_direction;
use crate::lighting::weather::render_clouds::RenderClouds;
use crate::lighting::weather::render_directional_light::RenderDirectionalLight;
use crate::lighting::weather::render_fog::RenderFog;
use crate::lighting::weather::render_lightning_strike::RenderLightningStrike;
use crate::lighting::weather::render_rainfall::RenderRainfall;
use crate::lighting::weather::render_sky::RenderSky;
use crate::lighting::weather::render_sky_reflection::RenderSkyReflection;
use crate::lighting::wind::render_tree_wind::RenderTreeWind;
use crate::lighting::wind::render_wind::RenderWind;
use crate::view::asset::render_asset_lighting::RenderAssetLighting;

/// Lowest ambient light that `phase_combine` allows.
const MINIMUM_AMBIENT: f32 = 0.001;

/// Sky texture of `default_clear` at noon, and its irradiance cube below.
const DEFAULT_SKY: &str = "sky\\sky_7_cube";
const DEFAULT_SKY_ENVIRONMENT: &str = "sky\\sky_7_cube#small";

/// Lighting of a scene, in the terms of a weather keyframe.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLighting {
  /// Direction sunlight travels, in renderer space, of unit length.
  pub sun_direction: Vec3,
  /// Colour of the sun (`sun_color`).
  pub sun_color: Vec3,
  /// Directional lights beside the sun; a level's weather has none.
  pub directional_lights: Vec<RenderDirectionalLight>,
  /// Strength of reflections of studio light panels around the viewer; 0 for none, as in any weather.
  pub studio: f32,
  /// Colour of the hemisphere light (`hemisphere_color`).
  pub hemisphere_color: Vec3,
  /// Colour of the ambient light (`ambient_color`).
  pub ambient_color: Vec3,
  /// Mean colour of the sky's irradiance, used while the irradiance cube is not loaded.
  pub sky_irradiance: Vec3,
  /// Distance fog, or `None`.
  pub fog: Option<RenderFog>,
  pub sky: RenderSky,
  /// Sway of the trees, or `None` when they stand still.
  pub trees: Option<RenderTreeWind>,
  /// `water_intensity`: brightness of soft water's depth and foam, 1 on a clear day.
  pub water_intensity: f32,
  /// `sun_shafts_intensity`: density of the sun's light shafts, 0 for none.
  pub sun_shafts: f32,
  /// Rain, or `None` in dry weather.
  pub rain: Option<RenderRainfall>,
  /// Wind, which moves the foliage, tilts the rain and drives refractive water.
  pub wind: RenderWind,
  /// How surfaces reflect the sky.
  pub sky_reflection: RenderSkyReflection,
  /// Whether the lights' colour tints their specular, and a surface's lit colour its reflection of the sky.
  ///
  /// Where surfaces are shaded by the shared BRDF, the lights' colour tints their specular either way.
  pub is_specular_tinted: bool,
  /// Whether the separable bloom (`RenderBloomMode::Separable`) blurs to one side only.
  pub is_bloom_one_sided: bool,
  /// Lightning that strikes this frame, or `None`.
  pub lightning_strike: Option<RenderLightningStrike>,
  /// Weather time in seconds since midnight; the physical light level takes the sun's height from it.
  pub time_of_day: f32,
}

impl RenderLighting {
  /// Returns the normalised sun direction, or zero when it is zero.
  pub fn get_sun_direction(&self) -> Vec3 {
    self.sun_direction.normalize_or_zero()
  }

  /// Returns the sun's colour times `r2_sun_lumscale`.
  pub fn get_sun_color(&self, scales: &RenderLightScales) -> Vec3 {
    self.sun_color * scales.sun
  }

  /// Returns the sun's specular strength (`Ldynamic_color.w`): `u_diffuse2s` of its scaled colour (`r2_types.h`).
  ///
  /// The engine's lighting and the authored light level use it; the physical level has its own daylight.
  pub fn get_sun_specular(&self, scales: &RenderLightScales) -> f32 {
    get_light_specular(self.get_sun_color(scales), false)
  }

  /// Returns the density of the sun's shafts, raised by `r2_sunshafts_min`.
  pub fn get_sun_shafts(&self, shafts: &RenderSunShafts) -> f32 {
    self.sun_shafts * (1.0 - shafts.minimum) + shafts.minimum
  }

  /// Returns `L_ambient` as combine binds it: doubled, held above a minimum, times `r2_sun_lumscale_amb`.
  pub fn get_ambient(&self, scales: &RenderLightScales) -> Vec3 {
    (self.ambient_color * 2.0).max(Vec3::splat(MINIMUM_AMBIENT)) * scales.ambient
  }

  /// Returns `env_color.rgb` as combine binds it.
  ///
  /// `CEnvDescriptorMixer::lerp` adds `EPS`, so a black hemisphere is never exactly zero, and `phase_combine` then
  /// doubles it times `r2_sun_lumscale_hemi`.
  pub fn get_environment(&self, scales: &RenderLightScales) -> Vec3 {
    (self.hemisphere_color * 2.0 + EPS) * 2.0 * scales.hemi
  }
}

impl RenderLighting {
  /// Returns the lighting of an asset viewer: the default noon in grey, tinted and scaled by `rig`.
  ///
  /// The grey light shows an asset's own colours. There is no fog, wind or rain, and trees stand still.
  pub fn for_asset(rig: &RenderAssetLighting) -> Self {
    let noon: Self = Self::default();
    let grey = |color: Vec3| -> Vec3 { Vec3::splat(luminance(color)) };
    let tinted = |color: Vec3, tint: [f32; 3], intensity: f32| -> Vec3 { grey(color) * Vec3::from(tint) * intensity };
    let elevation: f32 = rig.sun_elevation.to_radians();
    let azimuth: f32 = rig.sun_azimuth.to_radians();
    // Position of the light, negated below to give the direction it travels.
    let position: Vec3 = Vec3::new(
      elevation.cos() * azimuth.sin(),
      elevation.sin(),
      elevation.cos() * azimuth.cos(),
    );

    Self {
      sun_direction: -position,
      sun_color: tinted(noon.sun_color, rig.sun_color, rig.sun_intensity),
      hemisphere_color: tinted(noon.hemisphere_color, rig.ambient_color, rig.ambient_intensity),
      ambient_color: tinted(noon.ambient_color, rig.ambient_color, rig.ambient_intensity),
      sky_irradiance: grey(noon.sky_irradiance),
      fog: None,
      trees: None,
      rain: None,
      wind: RenderWind::default(),
      ..noon
    }
  }
}

impl Default for RenderLighting {
  /// Returns noon of `default_clear` without its fog; the irradiance is the measured mean of its `sky_7_cube#small`.
  fn default() -> Self {
    Self {
      sun_direction: get_renderer_sun_direction(-68.999985, -30.0),
      sun_color: Vec3::new(0.905882, 0.839216, 0.694118),
      directional_lights: Vec::new(),
      studio: 0.0,
      hemisphere_color: Vec3::new(0.470588, 0.368627, 0.329412),
      ambient_color: Vec3::splat(0.02),
      sky_irradiance: Vec3::new(0.5, 0.511, 0.548),
      fog: None,
      sky: RenderSky {
        textures: [Some(DEFAULT_SKY.to_owned()), Some(DEFAULT_SKY.to_owned())],
        environments: [
          Some(DEFAULT_SKY_ENVIRONMENT.to_owned()),
          Some(DEFAULT_SKY_ENVIRONMENT.to_owned()),
        ],
        blend: 0.0,
        color: Vec3::splat(0.851001),
        brightness: 0.66,
        is_tonemapped: false,
        rotation: 0.0,
        clouds: RenderClouds {
          textures: [None, None],
          color: Vec4::ZERO,
          rotation: 0.0,
        },
        sun: None,
      },
      trees: Some(RenderTreeWind::default()),
      water_intensity: 1.0,
      sun_shafts: 0.0,
      rain: None,
      wind: RenderWind::default(),
      sky_reflection: RenderSkyReflection::SurfaceGloss,
      is_specular_tinted: false,
      is_bloom_one_sided: false,
      lightning_strike: None,
      time_of_day: 12.0 * 3600.0,
    }
  }
}
