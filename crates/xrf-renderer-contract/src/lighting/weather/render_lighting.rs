use xrf_math::glam::Vec3;

use crate::feature::lighting::model::render_light_scales::RenderLightScales;
use crate::feature::weather::render_sun_shafts::RenderSunShafts;
use crate::lighting::lamp::light_specular::get_light_specular;
use crate::lighting::luminance::luminance;
use crate::lighting::weather::render_daylight::RenderDaylight;
use crate::lighting::weather::render_directional_light::RenderDirectionalLight;
use crate::lighting::weather::render_fog::RenderFog;
use crate::lighting::weather::render_lightning_strike::RenderLightningStrike;
use crate::lighting::weather::render_rainfall::RenderRainfall;
use crate::lighting::weather::render_sky::RenderSky;
use crate::lighting::weather::render_sky_reflection::RenderSkyReflection;
use crate::lighting::wind::render_foliage_sway::RenderFoliageSway;
use crate::lighting::wind::render_wind::RenderWind;
use crate::view::asset::render_asset_lighting::RenderAssetLighting;

/// Lighting and weather of a scene. Its colours are display values, at the strength surfaces are lit with.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLighting {
  /// Direction sunlight travels, in renderer space, of unit length.
  pub sun_direction: Vec3,
  /// Colour of the sun, or of the moon by night.
  pub sun_color: Vec3,
  /// Directional lights beside the sun; a level's weather has none.
  pub directional_lights: Vec<RenderDirectionalLight>,
  /// Strength of reflections of studio light panels around the viewer; 0 for none, as in any weather.
  pub studio: f32,
  /// Colour of the sky's light, which multiplies its irradiance.
  pub sky_light_color: Vec3,
  /// Colour of the light that reaches every surface from every side.
  pub ambient_color: Vec3,
  /// Mean colour of the sky's irradiance, used while the irradiance cube is not loaded.
  pub sky_irradiance: Vec3,
  /// Distance fog, or `None`.
  pub fog: Option<RenderFog>,
  pub sky: RenderSky,
  /// Sway of the trees, or `None` while trees and grass stand still.
  pub tree_sway: Option<RenderFoliageSway>,
  /// Brightness of soft water's depth and foam, 1 on a clear day.
  pub water_intensity: f32,
  /// Density of the sun's light shafts, 0 for none.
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
  /// Real sun and moon, from which the physical light levels take their light.
  pub daylight: RenderDaylight,
}

impl RenderLighting {
  /// Ambient light that an asset viewer keeps with all its lights down, which an adapting exposure can still raise.
  const LEAST_ASSET_AMBIENT: f32 = 0.001;

  /// Returns the normalised sun direction, or zero when it is zero.
  pub fn get_sun_direction(&self) -> Vec3 {
    self.sun_direction.normalize_or_zero()
  }

  /// Returns the sun's colour at the look's `scales`.
  pub fn get_sun_color(&self, scales: &RenderLightScales) -> Vec3 {
    self.sun_color * scales.sun
  }

  /// Returns the sun's specular strength from its scaled colour (`get_light_specular`).
  ///
  /// Display-encoded lighting and the authored light level use it; the physical level has its own daylight.
  pub fn get_sun_specular(&self, scales: &RenderLightScales) -> f32 {
    get_light_specular(self.get_sun_color(scales), false)
  }

  /// Returns the density of the sun's shafts, raised to the least of `shafts`.
  pub fn get_sun_shafts(&self, shafts: &RenderSunShafts) -> f32 {
    self.sun_shafts * (1.0 - shafts.minimum) + shafts.minimum
  }

  /// Returns the ambient light's colour at the look's `scales`.
  pub fn get_ambient(&self, scales: &RenderLightScales) -> Vec3 {
    self.ambient_color * scales.ambient
  }

  /// Returns the colour of the sky's light at the look's `scales`.
  pub fn get_sky_light(&self, scales: &RenderLightScales) -> Vec3 {
    self.sky_light_color * scales.sky_light
  }

  /// Returns the lighting of an asset viewer: the default noon in grey, tinted and scaled by `rig`, under `sky`.
  ///
  /// The grey light shows an asset's own colours. There is no fog, wind or rain, and trees stand still.
  pub fn for_asset(rig: &RenderAssetLighting, sky: &RenderSky) -> Self {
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
      sky_light_color: tinted(noon.sky_light_color, rig.ambient_color, rig.ambient_intensity),
      ambient_color: tinted(noon.ambient_color, rig.ambient_color, rig.ambient_intensity)
        .max(Vec3::splat(Self::LEAST_ASSET_AMBIENT)),
      sky_irradiance: grey(noon.sky_irradiance),
      sky: sky.clone(),
      ..noon
    }
  }
}

impl Default for RenderLighting {
  /// Returns a clear, dry and windless noon, under a sky without a picture.
  fn default() -> Self {
    Self {
      sun_direction: Vec3::new(0.8085043, -0.5, -0.31035596),
      sun_color: Vec3::new(0.905882, 0.839216, 0.694118),
      directional_lights: Vec::new(),
      studio: 0.0,
      sky_light_color: Vec3::new(1.882352, 1.474508, 1.317648),
      ambient_color: Vec3::splat(0.04),
      sky_irradiance: Vec3::new(0.5, 0.511, 0.548),
      fog: None,
      sky: RenderSky::default(),
      tree_sway: None,
      water_intensity: 1.0,
      sun_shafts: 0.0,
      rain: None,
      wind: RenderWind::default(),
      sky_reflection: RenderSkyReflection::SurfaceGloss,
      is_specular_tinted: false,
      is_bloom_one_sided: false,
      lightning_strike: None,
      daylight: RenderDaylight::default(),
    }
  }
}
