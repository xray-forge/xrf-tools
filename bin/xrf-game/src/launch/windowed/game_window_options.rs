use xrf_game_platform::PlatformDisplay;
use xrf_game_settings::GamePreset;

use crate::arguments::game_development_arguments::GameDevelopmentArguments;
use crate::arguments::game_window_arguments::GameWindowArguments;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::launch::windowed::game_launch_endpoint::GameLaunchEndpoint;

/// Options of a windowed run for its window, control endpoint, settings and level. A headless run has none of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameWindowOptions {
  /// Control endpoint served, if any.
  pub endpoint: Option<GameLaunchEndpoint>,
  /// Whether window keyboard, mouse and gamepads play from the start.
  pub window_input: GameWindowInputArgument,
  /// Whether a hidden window's frames are drawn (`--draw-hidden`).
  pub is_drawn_hidden: bool,
  /// Window's place: the desktop, or no screen (`--offscreen`).
  pub display: PlatformDisplay,
  /// Preset that replaces the settings file's.
  pub preset: Option<GamePreset>,
  /// Per-run settings as `path=value`, applied in order and never saved.
  pub sets: Vec<String>,
  /// Whether the run is a development one, which takes development commands and options
  /// (`GameDevelopmentArguments::is_development`).
  pub is_development: bool,
}

impl Default for GameWindowOptions {
  /// Returns the options of a command line that names none: window input on, and this build's level.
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
  /// Reads the options that `arguments` name. Window input is on by default, or off for an offscreen window, which no
  /// keyboard or mouse reaches. `--mcp` wins over `--listen`.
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
