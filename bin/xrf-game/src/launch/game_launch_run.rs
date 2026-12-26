use std::path::PathBuf;

use crate::launch::game_console_plan::GameConsolePlan;
use crate::launch::game_replay_plan::GameReplayPlan;
use crate::launch::game_tree_options::GameTreeOptions;
use crate::launch::windowed::game_windowed_plan::GameWindowedPlan;

/// A run on a game tree, with the log and the crash handler started: each kind holds what it takes and nothing another
/// does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLaunchRun {
  /// A window opens, on the menu or on a game started at once.
  Windowed(GameWindowedPlan),
  /// A recording replays fast-forwarded to its end with no window, renderer, audio, settings or endpoint (`verify`),
  /// the run ending there with the verdict.
  Verify {
    /// The tree it replays on.
    tree: GameTreeOptions,
    /// The recording and what the replay does beside stepping it.
    replay: GameReplayPlan,
  },
  /// Console lines run with no window (`console`).
  Console(GameConsolePlan),
  /// The tree's configs are checked with no game (`validate-configs`), the exit code saying whether one failed.
  ValidateConfigs {
    /// The tree checked.
    tree: GameTreeOptions,
    /// Whether the report is printed as JSON in place of lines.
    is_json: bool,
  },
  /// The tree's definition files are written from its configs with no game (`import-definitions`).
  ImportDefinitions {
    /// The tree whose configs are read.
    tree: GameTreeOptions,
    /// Directory written to.
    directory: PathBuf,
    /// Whether files already there are replaced.
    is_forced: bool,
  },
}

impl GameLaunchRun {
  /// Returns whether the run is for a game, so an error ending it is a crash to report. One that only reads configs
  /// refuses what it is given, and saves a report for a panic alone.
  pub fn is_game(&self) -> bool {
    match self {
      Self::Windowed(_) | Self::Verify { .. } | Self::Console(_) => true,
      Self::ValidateConfigs { .. } | Self::ImportDefinitions { .. } => false,
    }
  }

  /// Returns whether a person is taken to watch the run, so a dialog may wait for them: only for a window
  /// ([`GameWindowedPlan::is_attended`]), as a tool or a terminal starts any other.
  pub fn is_attended(&self) -> bool {
    match self {
      Self::Windowed(plan) => plan.is_attended(),
      Self::Verify { .. } | Self::Console(_) | Self::ValidateConfigs { .. } | Self::ImportDefinitions { .. } => false,
    }
  }
}
