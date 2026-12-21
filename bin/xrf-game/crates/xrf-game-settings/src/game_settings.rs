use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{RenderSettings, RenderUpscalingSettings, RenderViewFeatures};
use xrf_setting_schema::SettingSchema;
use xrf_world::WorldSettings;

use crate::game_audio_settings::GameAudioSettings;
use crate::game_cache_settings::GameCacheSettings;
use crate::game_input_settings::GameInputSettings;
use crate::game_interface_settings::GameInterfaceSettings;
use crate::game_streaming_settings::GameStreamingSettings;
use crate::game_window_settings::GameWindowSettings;

/// Game settings for rendering, the world, window, input, audio, interface, level streaming and caching: a preset
/// overridden by the settings file and arguments. Groups reuse the renderer's and the world's contracts where they
/// exist, so every one of their settings is a game setting. Its schema is every group's under the group's name, each
/// setting reached by its keys from the group (`render`, `frameRate`, `limit`) and held as its group holds it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize, SettingSchema)]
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
  /// How the player's screens show items.
  pub interface: GameInterfaceSettings,
  /// Which levels beside the one played are kept loaded.
  pub streaming: GameStreamingSettings,
  /// Whether what the game derives from the tree is kept between runs.
  pub cache: GameCacheSettings,
}
