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

/// Named base for game settings, overridden by the settings file and arguments.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GamePreset {
  /// Every enhanced mode in linear light, each at the cheapest quality measured to look as its best, except ray
  /// reconstruction and traced occlusion.
  #[default]
  High,
  /// High, its trees' shadows swaying in every cascade and twice as often: the nearest two at 60 a second, the far two
  /// at 30.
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

  /// Returns the preset as the panels name it to a user.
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
    // The temporal resolve the cut-outs' hashed alpha and the jitter are for: DLSS at the window's size, which a GPU
    // or build without it resolves with FSR.
    view.antialiasing = RenderAntialiasing::Dlss;
    // Linear light, the weathers' and the lamps' authored levels shown through Khronos' PBR Neutral, which keeps their
    // hues where the engine's curve bends them.
    view.color_space = RenderColorSpace::Linear;
    view.display_transform = RenderDisplayTransform::PbrNeutral;
    // The sky's bands smoothed in its own textures, which leaves the rest of the frame as drawn.
    view.debanding.mode = RenderDebandingMode::Smoothed;
    view.mip_chain_bloom.mode = RenderBloomMode::MipChain;
    view.fog.mode = RenderFogMode::Height;
    view.glass.mode = RenderGlassMode::Refractive;
    // The flow-field foliage motion, each tuft stood along its ground's slope, planted to 250 m (at 150 m, GAMMA's
    // extreme, the far slopes seen from a rise stand bare; 250 m costs 0.1 to 0.25 ms more) and casting its own shadows
    // in the sun's two nearest cascades out to 75 m, where a third cascade's cards cost more than they show.
    view.grass.foliage.mode = RenderFoliageMode::FlowField;
    view.grass.is_aligned = true;
    view.grass.is_shadowed = true;
    view.grass.radius = 250.0;
    view.grass.shadow_cascades = 2;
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
    // The terrain marched over its details' heights at the default steps, which looked as 16 did.
    view.parallax.mode = RenderParallaxMode::Occlusion;
    // Wet surfaces that build up and dry, puddles, and drops bending the scene behind them.
    view.rain.mode = RenderRainMode::Puddles;
    view.rain.drops = RenderRainDropsMode::RefractiveDrops;
    // Traced where the GPU traces rays, at the default half size, roughness and interval (a missed pixel traced every
    // other frame). The rays go their full 200 m, so a river shows the trees past a bridge as far as they stand, at no
    // cost measured over 150 m.
    view.reflections.distance = 200.0;
    view.reflections.mode = RenderReflectionMode::ScreenSpace;
    view.reflections.is_traced = true;
    view.reflections.probe = RenderReflectionProbeResolution::R1024;
    view.reflections.steps = 96;
    view.reflections.trace_roughness = defaults.reflections.trace_roughness;
    // Contact shadows under the cascades at the default lights and half the frame's size, in the fewest steps under
    // which the ground beneath a tuft did not flicker: at 16 or 20 dark marks came and went there, and 24 cost 0.03 ms
    // more than 16 at 4K, where the full size costs 0.23; the cascades' default filter; the trees swaying in the near
    // two cascades alone, which Ultra sways in all four.
    view.shadows.contact.mode = RenderContactShadowMode::ScreenSpace;
    view.shadows.contact.steps = 24;
    view.shadows.sway_cascades = 2;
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
    // 30 frames a second while the game is in the background: its window unfocused or minimised.
    settings.render.frame_rate.background_limit = Some(30);

    settings
  }
}
