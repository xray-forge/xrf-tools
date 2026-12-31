use std::path::PathBuf;

use xrf_game_state::TimeToKillRequest;

use crate::launch::game_console_plan::GameConsolePlan;
use crate::launch::game_import_xray_definitions_plan::GameImportXrayDefinitionsPlan;
use crate::launch::game_replay_plan::GameReplayPlan;
use crate::launch::game_tree_options::GameTreeOptions;
use crate::launch::windowed::game_windowed_plan::GameWindowedPlan;

/// Run on a game tree, with the log and the crash handler started. Each kind holds only its own options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLaunchRun {
  /// Window opened on the menu or on a game started at once.
  Windowed(GameWindowedPlan),
  /// Recording replayed fast-forwarded to its end with no window, renderer, audio, settings or endpoint (`verify`). The
  /// run ends there with the verdict.
  Verify {
    /// Tree it replays on.
    tree: GameTreeOptions,
    /// Recording and the work done beside stepping it.
    replay: GameReplayPlan,
  },
  /// Console lines run with no window (`console`).
  Console(GameConsolePlan),
  /// Scenarios of files played with no window (`run-scenarios`). The exit code is 2 when one failed.
  RunScenarios {
    /// Tree they are played on.
    tree: GameTreeOptions,
    /// Files and directories with the scenarios.
    paths: Vec<PathBuf>,
    /// Scenarios to run, in order; every one without any.
    names: Vec<String>,
    /// Whether the reports are printed as JSON instead of text.
    is_json: bool,
  },
  /// Check of the tree's configs with no game (`validate-configs`). The exit code is 3 when a check failed.
  ValidateConfigs {
    /// Tree checked.
    tree: GameTreeOptions,
    /// Whether the report is printed as JSON instead of lines.
    is_json: bool,
  },
  /// Shots and seconds that the tree's guns take to kill, with no game (`time-to-kill`).
  TimeToKill {
    /// Tree whose definitions are read.
    tree: GameTreeOptions,
    /// Guns, target and gear.
    request: TimeToKillRequest,
    /// Whether the report is printed as JSON instead of text.
    is_json: bool,
  },
  /// Definition files written from the tree's configs and spawn with no game (`import-xray-definitions`).
  ImportXrayDefinitions(GameImportXrayDefinitionsPlan),
}

impl GameLaunchRun {
  /// Returns the tree the run is on.
  pub fn get_tree(&self) -> &GameTreeOptions {
    match self {
      Self::Windowed(plan) => &plan.tree,
      Self::Console(plan) => &plan.tree,
      Self::ImportXrayDefinitions(plan) => &plan.tree,
      Self::Verify { tree, .. }
      | Self::RunScenarios { tree, .. }
      | Self::ValidateConfigs { tree, .. }
      | Self::TimeToKill { tree, .. } => tree,
    }
  }

  /// Returns whether the run takes development commands (`--development`).
  pub fn is_development(&self) -> bool {
    match self {
      Self::Windowed(plan) => plan.window.is_development,
      Self::Console(plan) => plan.is_development,
      Self::Verify { .. }
      | Self::RunScenarios { .. }
      | Self::ValidateConfigs { .. }
      | Self::TimeToKill { .. }
      | Self::ImportXrayDefinitions(_) => false,
    }
  }

  /// Returns whether the run plays a game, so that a monitor watches it for native crashes and freezes.
  pub fn is_game(&self) -> bool {
    match self {
      Self::Windowed(_) | Self::Verify { .. } | Self::RunScenarios { .. } | Self::Console(_) => true,
      Self::ValidateConfigs { .. } | Self::TimeToKill { .. } | Self::ImportXrayDefinitions(_) => false,
    }
  }

  /// Returns whether an error that ends the run is reported as a crash. A run without a window tells it where it was
  /// started, and is refused so often that its reports would push out the crashes. A panic before the error is reported
  /// for any run.
  pub fn is_error_reported(&self) -> bool {
    matches!(self, Self::Windowed(_))
  }

  /// Returns whether a person is assumed to watch the run, so that a dialog may wait for them. Only a window is watched
  /// ([`GameWindowedPlan::is_attended`]), since a tool or a terminal starts any other run.
  pub fn is_attended(&self) -> bool {
    match self {
      Self::Windowed(plan) => plan.is_attended(),
      Self::Verify { .. }
      | Self::Console(_)
      | Self::RunScenarios { .. }
      | Self::ValidateConfigs { .. }
      | Self::TimeToKill { .. }
      | Self::ImportXrayDefinitions(_) => false,
    }
  }
}
