use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xray_level::LevelAiIdentity;
use xrf_renderer_core::RenderGpu;

use crate::ai::ai_map_covers::AiMapCovers;
use crate::compile::level_compile_settings::LevelCompileSettings;
use crate::compile::level_compile_step::LevelCompileStep;
use crate::light::bake::light_quality::LightQuality;
use crate::ray::ray_backend::RayBackend;
use crate::ray::ray_tracing::RayTracing;

/// Request to compile a level's directory.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelCompileRequest {
  /// Level's directory, `<levels>/<level>`, holding what `xray-level build` wrote; the compile writes there too.
  pub level: PathBuf,
  /// Steps to run, always in [`LevelCompileStep::ALL`]'s order; every step when empty.
  pub steps: Vec<LevelCompileStep>,
  /// Game data directory (`$game_data$`) holding `shaders_xrlc.xr`.
  pub gamedata: PathBuf,
  /// Textures roots (`$game_textures$`) searched before the game data's own `textures`, such as a decompile's output.
  pub textures: Vec<PathBuf>,
  /// Whether to replace existing outputs and remove surplus lightmap pages; otherwise an existing output refuses the
  /// compile before any step runs.
  pub is_forced: bool,
  /// Backend that traces the shadow rays of the light and details steps and the corner rays of the AI step.
  pub backend: RayBackend,
  /// Path of DXC's `dxcompiler.dll`, which the GPU backend needs for D3D12; it uses Vulkan without it.
  pub dxc: Option<PathBuf>,
  /// GPU to trace on, the high-performance one by default.
  pub gpu: Option<RenderGpu>,
  /// Covers the AI step computes.
  pub ai_covers: AiMapCovers,
  /// Identity of the AI map the level was decompiled from, kept while the graph is unchanged and used only when the
  /// level's directory has no map.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub ai_identity: Option<LevelAiIdentity>,
  /// Quality of the light step. It also decides the sun the geometry step writes to `build.lights`.
  pub light_quality: LightQuality,
}

impl LevelCompileRequest {
  /// Directory of the game's textures inside the game data.
  pub const TEXTURES_DIRECTORY: &'static str = "textures";

  /// Returns the textures roots in search order: the requested ones, then the game data's `textures` unless already
  /// listed.
  pub fn get_textures_roots(&self) -> Vec<PathBuf> {
    let game: PathBuf = self.gamedata.join(Self::TEXTURES_DIRECTORY);
    let mut roots: Vec<PathBuf> = self.textures.clone();

    if !roots.contains(&game) {
      roots.push(game);
    }

    roots
  }

  /// Creates the ray tracing one run of the compile shares.
  pub fn create_tracing(&self) -> RayTracing {
    RayTracing::new(self.backend, self.dxc.clone(), self.gpu)
  }

  /// Returns the settings of the compile, tracing with `tracing`.
  pub fn get_settings<'a>(&'a self, tracing: &'a RayTracing) -> LevelCompileSettings<'a> {
    LevelCompileSettings {
      steps: &self.steps,
      tracing,
      ai_covers: self.ai_covers,
      ai_identity: self.ai_identity,
      light_quality: self.light_quality,
    }
  }
}
