use xrf_game_platform::PlatformDisplay;
use xrf_game_settings::GamePreset;

use crate::arguments::game_development_arguments::GameDevelopmentArguments;
use crate::arguments::game_window_arguments::GameWindowArguments;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::launch::windowed::game_launch_endpoint::GameLaunchEndpoint;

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
  /// Where the window is: on the desktop, or on no screen (`--offscreen`).
  pub display: PlatformDisplay,
  /// Preset used in place of the settings file's.
  pub preset: Option<GamePreset>,
  /// Per-run settings as `path=value`, applied in order and never saved.
  pub sets: Vec<String>,
  /// Whether the run is a development one, running the development commands and taking the development options
  /// (`GameDevelopmentArguments::is_development`).
  pub is_development: bool,
}

impl Default for GameWindowOptions {
  /// The options of a command line naming none: no endpoint, window input on, a desktop window not drawn hidden, the
  /// settings file's preset and no per-run setting, at this build's level.
  fn default() -> Self {
    Self {
      endpoint: None,
      window_input: GameWindowInputArgument::default(),
      is_drawn_hidden: false,
      display: PlatformDisplay::Desktop,
      preset: None,
      sets: Vec::new(),
      is_development: GameDevelopmentArguments::IS_DEVELOPMENT_UNNAMED,
    }
  }
}

impl From<GameWindowArguments> for GameWindowOptions {
  /// The window options `arguments` name, window input on unless named, or off for an offscreen window, which no
  /// keyboard or mouse reaches; `--mcp` wins beside `--listen`, and the level is the one of `--development` and
  /// `--no-development` clap kept, the last named, else this build's.
  fn from(arguments: GameWindowArguments) -> Self {
    let GameWindowArguments {
      mcp,
      listen,
      window_input,
      draw_hidden,
      offscreen,
      preset,
      sets,
      development,
    } = arguments;

    Self {
      endpoint: if mcp {
        Some(GameLaunchEndpoint::Streams)
      } else if listen {
        Some(GameLaunchEndpoint::Listen)
      } else {
        None
      },
      window_input: window_input.unwrap_or(if offscreen {
        GameWindowInputArgument::Off
      } else {
        GameWindowInputArgument::default()
      }),
      is_drawn_hidden: draw_hidden,
      display: if offscreen {
        PlatformDisplay::Offscreen
      } else {
        PlatformDisplay::Desktop
      },
      preset,
      sets,
      is_development: development.is_development(),
    }
  }
}
