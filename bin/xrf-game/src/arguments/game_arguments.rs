use std::path::PathBuf;

use clap::Parser;
use xrf_game_settings::GamePreset;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::arguments::game_verb_argument::GameVerbArgument;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;

/// Game command line as clap reads it: game tree, the game started at once, movement mode, per-run settings over the
/// settings file, and the verb answered in place of a game. It is only the declaration; `GameLaunchPlan::read` judges
/// what it names and makes the run of it.
#[derive(Clone, Debug, Default, Parser)]
#[command(name = "xrf-game", version, about = "The XRF game", disable_help_subcommand = true)]
pub struct GameArguments {
  /// X-Ray game tree root: an installation with packed archives, or a loose `gamedata`. Without it the tree is the
  /// directory holding the executable.
  #[arg(long)]
  pub root: Option<PathBuf>,
  /// Spawn to start a new game from at once (`all` for `spawns\all.spawn`), as the console's `start` does; the level is
  /// the one its actor stands on. Without it the game starts with no game running.
  #[arg(long, value_name = "SPAWN")]
  pub start: Option<String>,
  /// Save file to open a game from at once, as the saves window opens one with no game running: its spawn and seed are
  /// the save's, so naming them is refused. With `--record`, the recording starts from it.
  #[arg(long, value_name = "FILE")]
  pub load: Option<PathBuf>,
  /// Replays the `--replay` to its end with no window, renderer, audio, settings or control endpoint, the simulation
  /// alone, and ends the run with the replay's verdict as `--exit-at-end` does, which it needs: a check of a recording
  /// that draws nothing. `--fast-forward`, `--record` and `--save-every` go with it; what a window, a bridge or the
  /// settings serve does not.
  #[arg(long)]
  pub headless: bool,
  /// Serves control endpoint requests over standard input and output, as the MCP bridge (`xrf-game-mcp`) starts the
  /// game; input ending quits.
  #[arg(long)]
  pub mcp: bool,
  /// Listens on a loopback port for the MCP bridge's `game_attach`, writing `attach.json` to the game directory; a
  /// bridge leaving quits nothing. Ignored with `--mcp`.
  #[arg(long)]
  pub listen: bool,
  /// Movement mode of every game the run starts, flying by default.
  #[arg(long, value_enum)]
  pub mode: Option<GameModeArgument>,
  /// Preset used in place of the settings file's.
  #[arg(long)]
  pub preset: Option<GamePreset>,
  /// Simulation seed of the game `--start` begins, so the same seed starts the same game; without it a new one is made
  /// and logged.
  #[arg(long)]
  pub seed: Option<u64>,
  /// Recording file of the game `--start` or `--load` begins, created anew: every command with its tick and a state
  /// digest each simulated second, until that game ends. Beside `--replay`, the replay is recorded again to its end
  /// with this build's digests, the way to keep a recording whose digests a change to the state moved.
  #[arg(long, value_name = "FILE")]
  pub record: Option<PathBuf>,
  /// Recording file to replay on the same tree, ignoring input until its end and logging digest mismatches, then
  /// playing on. Spawn, seed and mode come from the recording, so naming them is refused, as is `--record` naming the
  /// same file.
  #[arg(long, value_name = "FILE")]
  pub replay: Option<PathBuf>,
  /// Steps the `--replay`'s ticks back to back instead of each at its instant, so checking a recording takes the time
  /// its steps take rather than the time it was played for; from the replay's end the game plays at its rate.
  #[arg(long)]
  pub fast_forward: bool,
  /// Ends the run at the `--replay`'s end, its exit code the verdict: 0 when every digest matched or the replay was
  /// recorded again, 2 when it parted from its recording; a check that ends itself.
  #[arg(long)]
  pub exit_at_end: bool,
  /// Saves the `--replay`'s state and loads it back in place, in memory, every TICKS ticks to its end: a load that does
  /// not put back the state saved stops the game, its save kept beside the recording, and the replay's digests after
  /// each load tell whether the loaded game steps on as the saved one would. Not with `--record`.
  #[arg(long, value_name = "TICKS")]
  pub save_every: Option<u64>,
  /// Starts the game `--start`, `--load` or `--replay` begins paused at the first tick until `pause off`, the Pause key
  /// or `step`; a replay is then stepped from its start.
  #[arg(long)]
  pub paused: bool,
  /// Whether window keyboard, mouse and gamepads play from the start, `on` unless named. `off` leaves only control
  /// endpoint input, so an agent-driven run holds its pose until `window_input on`; close and resize work either way.
  #[arg(long, value_enum, value_name = "ON|OFF")]
  pub window_input: Option<GameWindowInputArgument>,
  /// Draws the window's frames while it is hidden, covered by others or minimised on macOS, as if it showed, so loads
  /// settle and captures answer wherever it is; nothing of them is presented, and they are drawn at the background
  /// frame rate. The MCP bridge starts the game with it; without it a hidden window draws nothing.
  #[arg(long)]
  pub draw_hidden: bool,
  /// Writes the shaders compiled into the game as `.wgsl` files to the directory named, `gamedata\shaders\xrf` under
  /// the tree without one, and quits: the sources a file of the same path under the tree's `shaders\xrf` overrides.
  #[arg(long, value_name = "DIRECTORY", num_args = 0..=1)]
  pub export_shaders: Option<Option<PathBuf>>,
  /// Per-run setting as a dotted path and value (`view.shadows.resolution=4096`), repeatable, applied in order and
  /// never saved.
  #[arg(long = "set", value_name = "PATH=VALUE")]
  pub sets: Vec<String>,
  /// The verb run in place of a game, `help`; none runs the game.
  #[command(subcommand)]
  pub verb: Option<GameVerbArgument>,
}
