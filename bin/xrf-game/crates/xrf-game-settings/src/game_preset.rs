use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{
  RenderAmbientOcclusionMethod, RenderAntialiasing, RenderBloomMode, RenderColorSpace, RenderContactShadowMode,
  RenderDebandingMode, RenderDisplayTransform, RenderFogMode, RenderFoliageMode, RenderGlassMode,
  RenderIndirectLightMode, RenderLightShadowFilter, RenderLowLatency, RenderParallaxMode, RenderRainDropsMode,
  RenderRainMode, RenderReflectionMode, RenderReflectionProbeResolution, RenderTerrainTiling, RenderTextureFiltering,
  RenderTonemapMode, RenderViewFeatures, RenderVolumetricMode, RenderWaterMode,
};

use crate::game_settings::GameSettings;

/// Named base for game settings, which the settings file and arguments override.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GamePreset {
  /// Every enhanced mode in linear light, except ray reconstruction and traced occlusion.
  ///
  /// Each runs at the cheapest quality that looks as good as its best.
  #[default]
  High,
  /// High, with tree shadows swaying in every cascade and twice as often: 60 times a second in the nearest two, 30 in
  /// the far two.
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

  /// Returns the preset's name as panels show it.
  pub fn get_label(self) -> &'static str {
    match self {
      Self::High => "High preset",
      Self::Ultra => "Ultra preset",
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

    settings.view.shadows.sway_cascades = RenderViewFeatures::default().shadows.sway_cascades;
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
    // Temporal antialiasing resolves the cut-outs' hashed alpha and the jitter. DLSS runs at the window's size, and a
    // GPU or build without it uses FSR.
    view.antialiasing = RenderAntialiasing::Dlss;
    // Linear light with Khronos' PBR Neutral, which keeps the hues that the engine's curve shifts.
    view.color_space = RenderColorSpace::Linear;
    view.display_transform = RenderDisplayTransform::PbrNeutral;
    // Smooths the sky's bands in its textures, leaving the rest of the frame unchanged.
    view.debanding.mode = RenderDebandingMode::Smoothed;
    view.mip_chain_bloom.mode = RenderBloomMode::MipChain;
    view.fog.mode = RenderFogMode::Height;
    view.glass.mode = RenderGlassMode::Refractive;
    // Foliage follows the wind's flow field and the ground's slope.
    //
    // At 150 m the far slopes seen from a rise are bare; 250 m costs 0.1 to 0.25 ms more. Shadows reach 75 m in the
    // nearest two cascades, since a third costs more than it shows.
    view.grass.foliage.mode = RenderFoliageMode::FlowField;
    view.grass.is_aligned = true;
    view.grass.is_shadowed = true;
    view.grass.radius = 250.0;
    view.grass.shadow_cascades = 2;
    view.grass.shadow_radius = 75.0;
    view.indirect_light.mode = RenderIndirectLightMode::ScreenSpace;
    view.indirect_light.steps = 2;
    // A depth prepass shades a pixel under stacked walls, decks and trunks once.
    view.is_depth_prepassed = true;
    view.is_occlusion_culled = true;
    view.lights.shadow_filter = RenderLightShadowFilter::Soft;
    // Impostors replace trees twice as far away as the engine's `r_ssaLOD_A` and `r_ssaLOD_B`. A clump's screen area
    // falls with distance squared and the thresholds are squared, so half of each does that.
    view.lod.ssa_a /= 2.0;
    view.lod.ssa_b /= 2.0;
    // Terrain details at the default step count, which looks as good as 16.
    view.parallax.mode = RenderParallaxMode::Occlusion;
    // Wet surfaces build up and dry, with puddles and refracting drops.
    view.rain.mode = RenderRainMode::Puddles;
    view.rain.drops = RenderRainDropsMode::RefractiveDrops;
    // Reflections are traced where the GPU supports it, at the default half size, roughness and interval, which traces
    // a missed pixel every other frame. 200 m shows the trees past a bridge over a river and costs no more than 150 m.
    view.reflections.distance = 200.0;
    view.reflections.mode = RenderReflectionMode::ScreenSpace;
    view.reflections.is_traced = true;
    view.reflections.probe = RenderReflectionProbeResolution::R1024;
    view.reflections.steps = 96;
    view.reflections.trace_roughness = defaults.reflections.trace_roughness;
    // Contact shadows at half the frame's size with the default lights and filter.
    //
    // 24 steps are the fewest without dark marks flickering under grass tufts; 16 and 20 flicker. They cost 0.03 ms
    // more than 16 at 4K, where the full size costs 0.23 ms. Trees sway in the near two cascades only.
    view.shadows.contact.mode = RenderContactShadowMode::ScreenSpace;
    view.shadows.contact.steps = 24;
    view.shadows.sway_cascades = 2;
    // Hex tiling hides the repeats of the terrain's details.
    view.terrain.tiling = RenderTerrainTiling::HexTiling;
    // The physical sun takes only the atmosphere's colour.
    view.sun_tint = 0.0;
    // The scene stays linear until one tonemap at the viewport's size, as an upscaler needs.
    view.tonemap = RenderTonemapMode::Output;
    // The sun and every lamp scatter in one froxel volume out to 200 m, which replaces the engine's sun shafts.
    view.volumetric.mode = RenderVolumetricMode::Froxels;
    view.volumetric.distance = 200.0;
    view.water.mode = RenderWaterMode::Refractive;

    settings.render.texture_filtering = RenderTextureFiltering::Anisotropic16;
    // Skips no mip level, the engine's full texture quality (`texture_lod 0`).
    settings.render.texture_lod = 0;
    // NVIDIA Reflex Low Latency where the GPU has it. Boost is left to the player, since it costs power.
    settings.render.low_latency = RenderLowLatency::On;
    // Reflex under vsync holds the frame rate below the display's refresh, so vsync is left to the player.
    settings.render.frame_rate.is_vsync = false;
    // 30 frames a second while the window is unfocused or minimised.
    settings.render.frame_rate.background_limit = Some(30);

    settings
  }
}
