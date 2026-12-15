use xrf_game_settings::GamePreset;

use crate::arguments::game_window_arguments::GameWindowArguments;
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

impl From<GameWindowArguments> for GameWindowOptions {
  /// The window options `arguments` name, window input on unless named; `--mcp` wins beside `--listen`.
  fn from(arguments: GameWindowArguments) -> Self {
    let GameWindowArguments {
      mcp,
      listen,
      window_input,
      draw_hidden,
      preset,
      sets,
    } = arguments;

    Self {
      endpoint: if mcp {
        Some(GameLaunchEndpoint::Streams)
      } else if listen {
        Some(GameLaunchEndpoint::Listen)
      } else {
        None
      },
      window_input: window_input.unwrap_or_default(),
      is_drawn_hidden: draw_hidden,
      preset,
      sets,
    }
  }
}
