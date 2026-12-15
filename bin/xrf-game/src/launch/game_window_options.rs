use xrf_game_settings::GamePreset;

use crate::arguments::game_window_arguments::GameWindowArguments;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::launch::game_launch_endpoint::GameLaunchEndpoint;

/// What a windowed run takes from the command line for its window, its control endpoint, its settings and its level,
/// none of which a headless run has.
#[derive(Clone, Debug, PartialEq, Eq)]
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
  /// Whether the run is a development one, running the development commands and taking the development options
  /// (`--development`, `--no-development`, else [`Self::IS_DEVELOPMENT_UNNAMED`]).
  pub is_development: bool,
}

impl GameWindowOptions {
  /// Whether a run is a development one when its command line names neither `--development` nor `--no-development`:
  /// in a build with debug assertions (`dev`, `dev-optimized`), not in a release build.
  pub const IS_DEVELOPMENT_UNNAMED: bool = cfg!(debug_assertions);
}

impl Default for GameWindowOptions {
  /// The options of a command line naming none: no endpoint, window input on, nothing drawn hidden, the settings
  /// file's preset and no per-run setting, at this build's level.
  fn default() -> Self {
    Self {
      endpoint: None,
      window_input: GameWindowInputArgument::default(),
      is_drawn_hidden: false,
      preset: None,
      sets: Vec::new(),
      is_development: Self::IS_DEVELOPMENT_UNNAMED,
    }
  }
}

impl From<GameWindowArguments> for GameWindowOptions {
  /// The window options `arguments` name, window input on unless named; `--mcp` wins beside `--listen`, and the level
  /// is the one of `--development` and `--no-development` clap kept, the last named, else this build's.
  fn from(arguments: GameWindowArguments) -> Self {
    let GameWindowArguments {
      mcp,
      listen,
      window_input,
      draw_hidden,
      preset,
      sets,
      development,
      no_development,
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
      is_development: development || (!no_development && Self::IS_DEVELOPMENT_UNNAMED),
    }
  }
}
