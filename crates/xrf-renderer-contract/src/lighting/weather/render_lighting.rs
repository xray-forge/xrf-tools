use xrf_engine_target::XrayEngine;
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
use crate::lighting::weather::render_rainfall::RenderRainfall;
use crate::lighting::weather::render_sky::RenderSky;
use crate::lighting::weather::render_thunderbolt_strike::RenderThunderboltStrike;
use crate::lighting::wind::render_tree_wind::RenderTreeWind;
use crate::lighting::wind::render_wind::RenderWind;
use crate::view::asset::render_asset_lighting::RenderAssetLighting;

/// The floor `phase_combine` keeps ambient above.
const MINIMUM_AMBIENT: f32 = 0.001;

/// The sky `default_clear` names at noon, and its irradiance cube.
const DEFAULT_SKY: &str = "sky\\sky_7_cube";
const DEFAULT_SKY_ENVIRONMENT: &str = "sky\\sky_7_cube#small";

/// What a scene is lit by, in the terms a weather keyframe uses.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLighting {
  /// The direction sunlight travels, in renderer space, of length one.
  pub sun_direction: Vec3,
  /// `sun_color`.
  pub sun_color: Vec3,
  /// What lights the scene from afar beside the sun; none in a level's weather.
  pub directional_lights: Vec<RenderDirectionalLight>,
  /// How strongly surfaces reflect the light panels of a studio about the viewer, zero for none, as in any weather.
  pub studio: f32,
  /// `hemisphere_color`.
  pub hemisphere_color: Vec3,
  /// `ambient_color`.
  pub ambient_color: Vec3,
  /// What the sky's irradiance cube returns, standing in for it while it is not up.
  pub sky_irradiance: Vec3,
  /// Distance fog, or none.
  pub fog: Option<RenderFog>,
  pub sky: RenderSky,
  /// How the trees sway, or none for trees standing still.
  pub trees: Option<RenderTreeWind>,
  /// `water_intensity`: how bright the depth of soft water and its foam are, one by a clear day.
  pub water_intensity: f32,
  /// `sun_shafts_intensity`: how dense the light shafts through the sun's shadow are, none at zero.
  pub sun_shafts: f32,
  /// How hard it rains, or none for a dry sky.
  pub rain: Option<RenderRainfall>,
  /// The weather's wind, which leans the rain and drives the refractive water's waves.
  pub wind: RenderWind,
  /// Whose shaders the scene is drawn by: its sky, and its surfaces' reflections.
  pub engine: XrayEngine,
  /// The bolt striking this frame, or none.
  pub thunderbolt: Option<RenderThunderboltStrike>,
  /// Seconds since midnight the weather stands at, which the physical light levels read the sun's height by.
  pub time_of_day: f32,
}

impl RenderLighting {
  /// The sun direction the passes bind: normalised, a zero one left zero since it points nowhere.
  pub fn get_sun_direction(&self) -> Vec3 {
    self.sun_direction.normalize_or_zero()
  }

  /// The sun's colour as the sun and the forward passes are lit by it: the weather's, times `r2_sun_lumscale`.
  pub fn get_sun_color(&self, scales: &RenderLightScales) -> Vec3 {
    self.sun_color * scales.sun
  }

  /// `Ldynamic_color.w`: what the sun contributes to specular, `u_diffuse2s` of its scaled colour (`r2_types.h`), as
  /// the engine's light and the authored levels weigh it; the physical levels' sun is the world's daylight.
  pub fn get_sun_specular(&self, scales: &RenderLightScales) -> f32 {
    get_light_specular(self.get_sun_color(scales), false)
  }

  /// The density the sun's shafts are drawn with: the keyframes', lifted by `r2_sunshafts_min` after the mix.
  pub fn get_sun_shafts(&self, shafts: &RenderSunShafts) -> f32 {
    self.sun_shafts * (1.0 - shafts.minimum) + shafts.minimum
  }

  /// `L_ambient` as combine binds it: doubled, floored, times `r2_sun_lumscale_amb`.
  pub fn get_ambient(&self, scales: &RenderLightScales) -> Vec3 {
    (self.ambient_color * 2.0).max(Vec3::splat(MINIMUM_AMBIENT)) * scales.ambient
  }

  /// `env_color.rgb` as combine binds it.
  ///
  /// `CEnvDescriptorMixer::lerp` adds `EPS` so a black hemisphere is never exactly zero, then `phase_combine` doubles
  /// it times `r2_sun_lumscale_hemi`.
  pub fn get_environment(&self, scales: &RenderLightScales) -> Vec3 {
    (self.hemisphere_color * 2.0 + EPS) * 2.0 * scales.hemi
  }
}

impl RenderLighting {
  /// An asset viewer's light: the default noon turned grey, so an asset shows its own colours, each part tinted and
  /// scaled by the viewer's rig; no fog, no sky, no wind, no rain.
  pub fn for_asset(rig: &RenderAssetLighting) -> Self {
    let noon: Self = Self::default();
    let grey = |color: Vec3| -> Vec3 { Vec3::splat(luminance(color)) };
    let tinted = |color: Vec3, tint: [f32; 3], intensity: f32| -> Vec3 { grey(color) * Vec3::from(tint) * intensity };
    let elevation: f32 = rig.sun_elevation.to_radians();
    let azimuth: f32 = rig.sun_azimuth.to_radians();
    // Where the light stands, turned into the way its light travels.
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
  /// Noon of `default_clear` without its fog; the sky irradiance is the measured mean of that keyframe's
  /// `sky_7_cube#small`.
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
      engine: XrayEngine::Vanilla,
      thunderbolt: None,
      time_of_day: 12.0 * 3600.0,
    }
  }
}
