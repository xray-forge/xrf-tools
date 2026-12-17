use clap::Args;
use xrf_game_settings::GamePreset;

use crate::arguments::game_development_arguments::GameDevelopmentArguments;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;

/// What a windowed run takes for its window, its control endpoint and its settings, as the menu and each verb opening a
/// window take it; `verify` and `export-shaders` open none and take none of it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Args)]
pub struct GameWindowArguments {
  /// Serves control endpoint requests over standard input and output, as the MCP bridge (`xrf-game-mcp`) starts the
  /// game; input ending quits.
  #[arg(long)]
  pub mcp: bool,
  /// Listens on a loopback port for the MCP bridge's `game_attach`, writing `attach.json` to the game directory; a
  /// bridge leaving quits nothing. Ignored with `--mcp`.
  #[arg(long)]
  pub listen: bool,
  /// Whether window keyboard, mouse and gamepads play from the start, `on` unless named. `off` leaves only control
  /// endpoint input, so an agent-driven run holds its pose until `window_input on`; close and resize work either way.
  #[arg(long, value_enum, value_name = "ON|OFF")]
  pub window_input: Option<GameWindowInputArgument>,
  /// Draws the window's frames while it is hidden, covered by others or minimised on macOS, as if it showed, so loads
  /// settle and captures answer wherever it is; nothing of them is presented, and they are drawn at the background
  /// frame rate. The MCP bridge starts the game with it; without it a hidden window draws nothing.
  #[arg(long)]
  pub draw_hidden: bool,
  /// Opens no window: the game is drawn offscreen at the settings' window size and the background frame rate, seen
  /// only in captures, on a machine with a desktop or without one. The window's own input is off unless
  /// `--window-input` says otherwise.
  #[arg(long, conflicts_with = "draw_hidden")]
  pub offscreen: bool,
  /// Preset used in place of the settings file's.
  #[arg(long)]
  pub preset: Option<GamePreset>,
  /// Per-run setting as a dotted path and value (`view.shadows.resolution=4096`), repeatable, applied in order and
  /// never saved.
  #[arg(long = "set", value_name = "PATH=VALUE")]
  pub sets: Vec<String>,
  /// The run's level.
  #[command(flatten)]
  pub development: GameDevelopmentArguments,
}
