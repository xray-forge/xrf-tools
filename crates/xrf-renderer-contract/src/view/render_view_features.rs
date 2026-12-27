use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::effects::render_glass_settings::RenderGlassSettings;
use crate::feature::effects::render_rain_settings::RenderRainSettings;
use crate::feature::image::bloom::render_bloom_settings::RenderBloomSettings;
use crate::feature::image::bloom::render_mip_chain_bloom_settings::RenderMipChainBloomSettings;
use crate::feature::image::display::render_debanding_settings::RenderDebandingSettings;
use crate::feature::image::display::render_display_transform::RenderDisplayTransform;
use crate::feature::image::display::render_grading_settings::RenderGradingSettings;
use crate::feature::image::display::render_image_corrections::RenderImageCorrections;
use crate::feature::image::display::render_tonemap_mode::RenderTonemapMode;
use crate::feature::image::render_camera_settings::RenderCameraSettings;
use crate::feature::image::render_exposure_settings::RenderExposureSettings;
use crate::feature::image::resolve::render_antialiasing::RenderAntialiasing;
use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_settings::RenderAmbientOcclusionSettings;
use crate::feature::lighting::lights::render_lights_settings::RenderLightsSettings;
use crate::feature::lighting::model::render_color_space::RenderColorSpace;
use crate::feature::lighting::model::render_light_level::RenderLightLevel;
use crate::feature::lighting::model::render_light_scales::RenderLightScales;
use crate::feature::lighting::render_indirect_light_settings::RenderIndirectLightSettings;
use crate::feature::lighting::render_shadow_settings::RenderShadowSettings;
use crate::feature::scene::render_grass_settings::RenderGrassSettings;
use crate::feature::scene::render_lod_settings::RenderLodSettings;
use crate::feature::scene::render_parallax_settings::RenderParallaxSettings;
use crate::feature::scene::render_terrain_settings::RenderTerrainSettings;
use crate::feature::tracing::render_reflection_settings::RenderReflectionSettings;
use crate::feature::weather::fog::render_fog_settings::RenderFogSettings;
use crate::feature::weather::render_sun_shafts::RenderSunShafts;
use crate::feature::weather::render_volumetric_settings::RenderVolumetricSettings;
use crate::feature::weather::water::render_water_settings::RenderWaterSettings;

/// Settings of every renderer feature for one view, one struct a feature.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderViewFeatures {
  pub exposure: RenderExposureSettings,
  /// Point of the frame at which it is tonemapped.
  pub tonemap: RenderTonemapMode,
  /// Space the light is computed in, either display-encoded values as in X-Ray or linear light.
  pub color_space: RenderColorSpace,
  /// Brightness of linear lighting's sources relative to each other and to daylight.
  pub light_level: RenderLightLevel,
  /// Share of the weather's sun colour in the sun's hue at the physical light level: 0 uses the atmosphere's alone, 1
  /// the weather's.
  #[setting(min = 0, max = 1)]
  pub sun_tint: f32,
  /// Transform that brings linear lighting's frame to the display.
  pub display_transform: RenderDisplayTransform,
  /// Grading of linear lighting's frame before its display transform.
  pub grading: RenderGradingSettings,
  /// Engine bloom; a tuning value set by the level's look.
  #[setting(tuning)]
  pub bloom: RenderBloomSettings,
  /// Bloom method, and the settings of the mip-chain bloom.
  pub mip_chain_bloom: RenderMipChainBloomSettings,
  /// Fog beyond the weather's keys: the engine's distance fog, or height fog.
  pub fog: RenderFogSettings,
  /// Smoothing of the sky's colour bands.
  pub debanding: RenderDebandingSettings,
  pub shadows: RenderShadowSettings,
  pub ambient_occlusion: RenderAmbientOcclusionSettings,
  /// Light that surfaces bounce onto each other, searched as the ambient occlusion settings say.
  pub indirect_light: RenderIndirectLightSettings,
  /// Reflections of glossy surfaces and of refractive water.
  pub reflections: RenderReflectionSettings,
  /// Falling rain, wet surfaces and puddles.
  pub rain: RenderRainSettings,
  pub lights: RenderLightsSettings,
  pub water: RenderWaterSettings,
  /// Glass: the engine's, or physically based.
  pub glass: RenderGlassSettings,
  pub grass: RenderGrassSettings,
  /// Step count and lowest density of the sun's shafts; a tuning value set by the weather.
  #[setting(tuning)]
  pub sun_shafts: RenderSunShafts,
  /// Light scattered by the air: the engine's shafts, or a froxel volume.
  pub volumetric: RenderVolumetricSettings,
  /// Level of detail of the static geometry.
  pub lod: RenderLodSettings,
  /// Edge smoothing of the finished frame.
  pub antialiasing: RenderAntialiasing,
  /// Parallax of the level's surfaces.
  pub parallax: RenderParallaxSettings,
  /// Tiling of the terrain's detail textures.
  pub terrain: RenderTerrainSettings,
  /// Camera effects on the resolved frame: motion blur, depth of field, vignette, grain and chromatic aberration.
  pub camera: RenderCameraSettings,
  /// Corrections of the finished frame; a tuning value set by the level's look.
  #[setting(tuning)]
  pub corrections: RenderImageCorrections,
  /// Console multipliers of the sun, the hemisphere and the ambient; a tuning value set by the level's look.
  #[setting(tuning)]
  pub light_scales: RenderLightScales,
  /// Strength at which the baked hemisphere darkens the ambient, 0 for none; a tuning value of the view itself.
  #[setting(min = 0, max = 1, tuning)]
  pub hemi_strength: f32,
  /// Whether surfaces hidden behind the last frame's depth are skipped.
  pub is_occlusion_culled: bool,
  /// Whether the depth of opaque surfaces is drawn first, so the G-buffer shades each pixel once. It costs a little
  /// where few surfaces overlap, such as open ground seen from above.
  pub is_depth_prepassed: bool,
}

impl Default for RenderViewFeatures {
  fn default() -> Self {
    Self {
      exposure: RenderExposureSettings::default(),
      tonemap: RenderTonemapMode::Combine,
      color_space: RenderColorSpace::Gamma,
      light_level: RenderLightLevel::Authored,
      sun_tint: 0.0,
      display_transform: RenderDisplayTransform::Engine,
      grading: RenderGradingSettings::default(),
      bloom: RenderBloomSettings::default(),
      mip_chain_bloom: RenderMipChainBloomSettings::default(),
      fog: RenderFogSettings::default(),
      debanding: RenderDebandingSettings::default(),
      shadows: RenderShadowSettings::default(),
      ambient_occlusion: RenderAmbientOcclusionSettings::default(),
      indirect_light: RenderIndirectLightSettings::default(),
      reflections: RenderReflectionSettings::default(),
      rain: RenderRainSettings::default(),
      lights: RenderLightsSettings::default(),
      water: RenderWaterSettings::default(),
      glass: RenderGlassSettings::default(),
      grass: RenderGrassSettings::default(),
      sun_shafts: RenderSunShafts::default(),
      volumetric: RenderVolumetricSettings::default(),
      lod: RenderLodSettings::default(),
      antialiasing: RenderAntialiasing::None,
      parallax: RenderParallaxSettings::default(),
      terrain: RenderTerrainSettings::default(),
      camera: RenderCameraSettings::default(),
      corrections: RenderImageCorrections::default(),
      light_scales: RenderLightScales::default(),
      hemi_strength: 1.0,
      is_occlusion_culled: true,
      is_depth_prepassed: false,
    }
  }
}
