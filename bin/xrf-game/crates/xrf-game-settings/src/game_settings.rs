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

/// Settings of the whole game: a preset overridden by the settings file and arguments.
///
/// Groups reuse the renderer's and the world's types where they exist, so all of their settings are game settings. The
/// schema names a setting by its keys from the group, such as `render`, `frameRate`, `limit`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameSettings {
  /// Per-frame settings: backend, GPU, texture filtering and quality.
  pub render: RenderSettings,
  /// View features: lighting, shadows, reflections, weather and the rest.
  pub view: RenderViewFeatures,
  /// Scene resolution and upscaling.
  pub upscaling: RenderUpscalingSettings,
  /// Reactions of the world to creatures and shots.
  pub world: WorldSettings,
  pub window: GameWindowSettings,
  /// Mouse sensitivity and player bindings.
  pub input: GameInputSettings,
  /// Sound volumes.
  pub audio: GameAudioSettings,
  /// Item pictures on the player's screens.
  pub interface: GameInterfaceSettings,
  /// Preloading of the levels next to the current one.
  pub streaming: GameStreamingSettings,
  /// Cache of the data derived from the tree.
  pub cache: GameCacheSettings,
}
