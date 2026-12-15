use xrf_game_settings::GamePreset;

use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::launch::game_launch_endpoint::GameLaunchEndpoint;

/// What a windowed run takes from the command line for its window, its control endpoint and its settings, none of
/// which a headless run has.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameWindowOptions {
  /// The control endpoint served; `None` serves no bridge.
  pub endpoint: Option<GameLaunchEndpoint>,
  /// Whether window keyboard, mouse and gamepads play from the start.
  pub window_input: GameWindowInputArgument,
  /// Whether the window's frames are drawn while it is hidden (`--draw-hidden`).
  pub is_drawn_hidden: bool,
  /// Preset used in place of the settings file's.
  pub preset: Option<GamePreset>,
  /// Per-run settings as `path=value`, applied in order and never saved.
  pub sets: Vec<String>,
}
