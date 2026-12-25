use std::path::PathBuf;

use xrf_game_movement::MovementMode;
use xrf_game_state::GameRules;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::launch::game_launch_endpoint::GameLaunchEndpoint;
use crate::launch::game_replay_plan::GameReplayPlan;
use crate::launch::game_window_options::GameWindowOptions;

/// What a run of the game is, as its command line asks: a window on the menu, a game started at once from a spawn, a
/// save or a recording, a recording verified to its end with nothing presenting it, console lines run with no window,
/// the tree's configs checked, the shaders exported, or a verb answered in place of a run. Only a windowed run
/// holds window options, and only a run starting a new game names its seed and rules, so a contradiction has no value
/// to stand in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLaunchRun {
  /// The window opens on the menu with no game running; every game later started moves in `mode`.
  Menu {
    /// Movement mode of every game the run starts.
    mode: MovementMode,
    /// The window, endpoint and settings.
    window: GameWindowOptions,
  },
  /// A new game starts at once from a spawn (`start`), as the console's `start` does.
  Start {
    /// Spawn name under the tree's `spawns`, checked to name one.
    spawn: String,
    /// Simulation seed; from the clock unless given.
    seed: Option<u64>,
    /// The rules the new game is played by: the difficulty named, the stalker's unless named.
    rules: GameRules,
    /// Recording file the game is recorded to, made anew.
    record: Option<PathBuf>,
    /// Whether the game is held at its first tick.
    is_paused: bool,
    /// Movement mode of every game the run starts.
    mode: MovementMode,
    /// The window, endpoint and settings.
    window: GameWindowOptions,
  },
  /// A game opens at once from a save file (`load`), its spawn and seed the save's.
  Load {
    /// Save file opened.
    file: PathBuf,
    /// Recording file the game is recorded to from the save, made anew.
    record: Option<PathBuf>,
    /// Whether the game is held at its first tick.
    is_paused: bool,
    /// Movement mode of every game the run starts.
    mode: MovementMode,
    /// The window, endpoint and settings.
    window: GameWindowOptions,
  },
  /// A recording replays in the window (`replay`), then the game plays on unless the run ends at its end.
  Replay {
    /// The recording and what the replay does beside stepping it.
    replay: GameReplayPlan,
    /// Whether the run ends at the replay's end, its exit code the verdict (`--exit-at-end`).
    is_exit_at_end: bool,
    /// Whether the replay is held at its first tick, then stepped from its start.
    is_paused: bool,
    /// The window, endpoint and settings.
    window: GameWindowOptions,
  },
  /// A recording replays fast-forwarded to its end with no window, renderer, audio, settings or endpoint (`verify`),
  /// the run ending there with the verdict.
  Verify(GameReplayPlan),
  /// Console lines run against games with no window, renderer, audio, settings or endpoint (`console`), the run ending
  /// at `quit`, at the input's end or at the first line that fails.
  Console {
    /// File of the lines; `None` for standard input.
    file: Option<PathBuf>,
    /// Directory the run's saves are kept in; `None` for a run that keeps none.
    saves: Option<PathBuf>,
    /// Whether the run is a development one, running the development commands.
    is_development: bool,
  },
  /// The tree's configs are checked with no game (`validate-configs`), the exit code saying whether one failed.
  ValidateConfigs {
    /// Whether the report is printed as JSON in place of lines.
    is_json: bool,
  },
  /// The shaders compiled into the game are written out and the run quits (`export-shaders`): to the directory named,
  /// else under the tree.
  ExportShaders {
    /// Directory written to; `None` for the tree's `gamedata\shaders\xrf`.
    directory: Option<PathBuf>,
  },
  /// How to write each kind of definition is written out in place of a run (`export-definition-docs`).
  ExportDefinitionDocs {
    /// Directory written to.
    directory: PathBuf,
  },
  /// The `help` verb answers in place of a run: the help, or with `--json` the game's description.
  Help {
    /// Whether the description is printed as JSON in place of the help.
    is_json: bool,
  },
}

impl GameLaunchRun {
  /// Returns the window options of a windowed run; `None` for `verify`, `console`, `validate-configs`,
  /// `export-shaders`, `export-definition-docs` or `help`, which open none.
  pub fn get_window(&self) -> Option<&GameWindowOptions> {
    match self {
      Self::Menu { window, .. }
      | Self::Start { window, .. }
      | Self::Load { window, .. }
      | Self::Replay { window, .. } => Some(window),
      Self::Verify(_)
      | Self::Console { .. }
      | Self::ValidateConfigs { .. }
      | Self::ExportShaders { .. }
      | Self::ExportDefinitionDocs { .. }
      | Self::Help { .. } => None,
    }
  }

  /// Returns the movement mode of every game the run starts, a replay's own aside: the one named, else walking.
  pub fn get_mode(&self) -> MovementMode {
    match self {
      Self::Menu { mode, .. } | Self::Start { mode, .. } | Self::Load { mode, .. } => *mode,
      Self::Replay { .. }
      | Self::Verify(_)
      | Self::Console { .. }
      | Self::ValidateConfigs { .. }
      | Self::ExportShaders { .. }
      | Self::ExportDefinitionDocs { .. }
      | Self::Help { .. } => MovementMode::from(GameModeArgument::default()),
    }
  }

  /// Returns whether a person is taken to watch the run, so a dialog may wait for them: not for a bridge's child
  /// (`--mcp`), a replay ending the run at its end, `verify`, `console`, `validate-configs`, `export-shaders`,
  /// `export-definition-docs` or `help`, which a tool or a terminal starts.
  pub fn is_attended(&self) -> bool {
    match self {
      Self::Replay {
        is_exit_at_end: true, ..
      }
      | Self::Verify(_)
      | Self::Console { .. }
      | Self::ValidateConfigs { .. }
      | Self::ExportShaders { .. }
      | Self::ExportDefinitionDocs { .. }
      | Self::Help { .. } => false,
      Self::Menu { window, .. }
      | Self::Start { window, .. }
      | Self::Load { window, .. }
      | Self::Replay { window, .. } => window.endpoint != Some(GameLaunchEndpoint::Streams),
    }
  }
}
