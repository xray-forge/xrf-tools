use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{RenderSettings, RenderUpscalingSettings, RenderViewFeatures};
use xrf_world::WorldSettings;

use crate::game_audio_settings::GameAudioSettings;
use crate::game_input_settings::GameInputSettings;
use crate::game_window_settings::GameWindowSettings;

/// Game settings for rendering, the world, window, input and audio: a preset overridden by the settings file and
/// arguments. Groups reuse the renderer's and the world's contracts where they exist, so every one of their settings is
/// a game setting.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSettings {
  /// Per-frame settings: backend, GPU, texture filtering and quality.
  pub render: RenderSettings,
  /// View features: lighting, shadows, reflections, weather and the rest.
  pub view: RenderViewFeatures,
  /// Scene resolution and upscaling.
  pub upscaling: RenderUpscalingSettings,
  /// How the world plays the game's creatures and shots.
  pub world: WorldSettings,
  pub window: GameWindowSettings,
  /// Mouse sensitivity and player bindings.
  pub input: GameInputSettings,
  /// Sound volumes.
  pub audio: GameAudioSettings,
}

impl GameSettings {
  /// The most frames a second the game draws whatever its settings, so a light scene or the menu never spends the GPU
  /// on thousands a second.
  pub const MAX_FRAME_RATE: u32 = 360;
}
