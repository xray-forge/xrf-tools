use clap::Args;
use clap::builder::{PossibleValuesParser, TypedValueParser};
use xrf_game_settings::GamePreset;

use crate::arguments::game_development_arguments::GameDevelopmentArguments;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;

/// Arguments of a run in a window, for the window, its control endpoint and its settings. The menu, `start`, `load` and
/// `replay` take them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Args)]
pub struct GameWindowArguments {
  /// Serves the control endpoint over standard input and output, as the MCP bridge (`xrf-game-mcp`) starts the game.
  /// The game quits when the input ends.
  #[arg(long)]
  pub mcp: bool,
  /// Listens on a loopback port for the MCP bridge's `game_attach`, and writes `attach.json` to the game directory. The
  /// game keeps running when a bridge leaves. Ignored with `--mcp`.
  #[arg(long)]
  pub listen: bool,
  /// Whether the window's keyboard, mouse and gamepads control the game from the start; `on` by default.
  ///
  /// With `off`, only the control endpoint does, so a run driven by an agent holds its pose until `window_input on`.
  /// Closing and resizing the window always work.
  #[arg(long, value_enum, value_name = "ON|OFF")]
  pub window_input: Option<GameWindowInputArgument>,
  /// Keeps drawing frames while the window is hidden: covered by others, or minimised on macOS.
  ///
  /// Loads then settle and captures work wherever the window is. The frames are drawn at the background frame rate and
  /// never presented. The MCP bridge starts the game with this option. Without it, a hidden window draws nothing.
  #[arg(long)]
  pub draw_hidden: bool,
  /// Opens no window and draws the game offscreen, visible only in captures. Works with or without a desktop.
  ///
  /// Frames have the window size of the settings and the background frame rate. Window input is off unless
  /// `--window-input` says otherwise.
  #[arg(long, conflicts_with = "draw_hidden")]
  pub offscreen: bool,
  /// Preset to use instead of the one in the settings file.
  #[arg(
    long,
    value_parser = PossibleValuesParser::new(GamePreset::ALL.map(GamePreset::get_name))
      .try_map(|name| name.parse::<GamePreset>()),
    ignore_case = true
  )]
  pub preset: Option<GamePreset>,
  /// Setting for this run only, as a dotted path and value (`view.shadows.resolution=4096`). May be repeated; the
  /// settings apply in order and are never saved.
  #[arg(long = "set", value_name = "PATH=VALUE")]
  pub sets: Vec<String>,
  /// The run's level.
  #[command(flatten)]
  pub development: GameDevelopmentArguments,
}
