use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{
  RENDER_MAX_CONTACT_SHADOW_LIGHTS, RENDER_MAX_SHADOW_FILTER, RenderAmbientOcclusionMethod, RenderAntialiasing,
  RenderBloomMode, RenderContactShadowMode, RenderDebandingMode, RenderFogMode, RenderFoliageMode, RenderGlassMode,
  RenderIndirectLightMode, RenderLightShadowFilter, RenderLowLatency, RenderParallaxMode, RenderRainDropsMode,
  RenderRainMode, RenderReflectionMode, RenderReflectionProbeResolution, RenderTerrainTiling, RenderTextureFiltering,
  RenderTonemapMode, RenderTraceSize, RenderViewFeatures, RenderVolumetricMode, RenderWaterMode,
};

use crate::game_settings::GameSettings;

/// Named base for game settings, overridden by the settings file and arguments.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GamePreset {
  /// Every enhanced mode at high quality, except ray reconstruction and traced occlusion.
  #[default]
  High,
  /// High, its trees' shadows swaying twice as often: the nearest two cascades at 60 a second, the far two at 30.
  Ultra,
}

/// Parses a preset name as the settings file or an argument writes it, in any case.
impl FromStr for GamePreset {
  type Err = String;

  fn from_str(name: &str) -> Result<Self, String> {
    Self::ALL
      .into_iter()
      .find(|preset| preset.get_name().eq_ignore_ascii_case(name.trim()))
      .ok_or_else(|| {
        let names: Vec<&str> = Self::ALL.into_iter().map(Self::get_name).collect();

        format!("the game has no preset '{name}': it has {}", names.join(", "))
      })
  }
}

impl GamePreset {
  /// Every preset, lowest first.
  pub const ALL: [Self; 2] = [Self::High, Self::Ultra];

  /// Returns the name used by the settings file and arguments.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::High => "high",
      Self::Ultra => "ultra",
    }
  }

  /// Returns the preset's settings over the renderer defaults.
  pub fn get_settings(self) -> GameSettings {
    match self {
      Self::High => Self::get_high(),
      Self::Ultra => Self::get_ultra(),
    }
  }

  fn get_ultra() -> GameSettings {
    let mut settings: GameSettings = Self::get_high();

    settings.view.shadows.sway_rates = vec![60.0, 60.0, 30.0, 30.0];

    settings
  }

  fn get_high() -> GameSettings {
    let mut settings: GameSettings = GameSettings::default();
    let defaults: RenderViewFeatures = RenderViewFeatures::default();
    let view: &mut RenderViewFeatures = &mut settings.view;

    // VBAO over XeGTAO, which lets light through behind grass and fences.
    view.ambient_occlusion.method = RenderAmbientOcclusionMethod::Vbao;
    view.ambient_occlusion.gtao.slices = 4;
    view.ambient_occlusion.gtao.steps = 3;
    view.ambient_occlusion.rtao.rays = 2;
    view.ambient_occlusion.vbao.steps = 8;
    // The temporal resolve the cut-outs' hashed alpha and the jitter are for: DLSS at the window's size, which a GPU
    // or build without it resolves with FSR.
    view.antialiasing = RenderAntialiasing::Dlss;
    // The sky's bands smoothed in its own textures, which leaves the rest of the frame as drawn.
    view.debanding.mode = RenderDebandingMode::Smoothed;
    view.mip_chain_bloom.mode = RenderBloomMode::MipChain;
    view.fog.mode = RenderFogMode::Height;
    view.glass.mode = RenderGlassMode::Refractive;
    // The flow-field foliage motion, each tuft stood along its ground's slope, planted to 300 m and casting its own
    // shadows in the sun's three nearest cascades out to 75 m.
    view.grass.foliage.mode = RenderFoliageMode::FlowField;
    view.grass.is_aligned = true;
    view.grass.is_shadowed = true;
    view.grass.radius = 300.0;
    view.grass.shadow_cascades = 3;
    view.grass.shadow_radius = 75.0;
    view.indirect_light.mode = RenderIndirectLightMode::ScreenSpace;
    view.indirect_light.steps = 2;
    // The opaque surfaces' depth drawn first, so a pixel under stacked walls, decks and trunks is shaded once.
    view.is_depth_prepassed = true;
    view.is_occlusion_culled = true;
    // Anomaly's soft shadows for the lights.
    view.lights.shadow_filter = RenderLightShadowFilter::Soft;
    // Trees stand in as impostors twice as far as the engine's: a clump's screen area falls with its distance squared
    // and the thresholds are squared, so half the engine's `r_ssaLOD_A` and `r_ssaLOD_B`.
    view.lod.ssa_a /= 2.0;
    view.lod.ssa_b /= 2.0;
    view.parallax.mode = RenderParallaxMode::Occlusion;
    view.parallax.steps = 32;
    // Wet surfaces that build up and dry, puddles, and drops bending the scene behind them.
    view.rain.mode = RenderRainMode::Puddles;
    view.rain.drops = RenderRainDropsMode::RefractiveDrops;
    // Traced at the frame's size up to the default roughness, and where the GPU traces rays every frame, the grass
    // reflected too.
    view.reflections.mode = RenderReflectionMode::ScreenSpace;
    view.reflections.is_grass_reflected = true;
    view.reflections.is_traced = true;
    view.reflections.probe = RenderReflectionProbeResolution::R1024;
    view.reflections.steps = 96;
    view.reflections.trace_interval = 1;
    view.reflections.trace_roughness = defaults.reflections.trace_roughness;
    view.reflections.trace_size = RenderTraceSize::Full;
    view.shadows.contact.mode = RenderContactShadowMode::ScreenSpace;
    view.shadows.contact.lights = RENDER_MAX_CONTACT_SHADOW_LIGHTS;
    view.shadows.contact.steps = 32;
    view.shadows.filter = RENDER_MAX_SHADOW_FILTER;
    // The terrain's details hex tiled, so no repeat of the ground lines up with the next.
    view.terrain.tiling = RenderTerrainTiling::HexTiling;
    // The physical light levels' sun in the atmosphere's colour alone.
    view.sun_tint = 0.0;
    // The scene held as linear light and tonemapped once at the viewport's size, as an upscaler wants it.
    view.tonemap = RenderTonemapMode::Output;
    // The sun and every lamp scattered in one froxel volume, in the engine's shafts' place, out to 200 m.
    view.volumetric.mode = RenderVolumetricMode::Froxels;
    view.volumetric.distance = 200.0;
    view.water.mode = RenderWaterMode::Refractive;

    settings.render.texture_filtering = RenderTextureFiltering::Anisotropic16;
    // The engine's full quality, `texture_lod 0`, as Anomaly's extreme preset sets it.
    settings.render.texture_lod = 0;
    // NVIDIA Reflex Low Latency where the GPU has it; Boost left to the player, as it costs power.
    settings.render.low_latency = RenderLowLatency::On;

    settings
  }
}
