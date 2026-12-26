use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_command::CommandSignature;
use xrf_game_presentation::GameConsole;
use xrf_game_tools::GameTools;
use xrf_logging::LogLevels;

use crate::directories::game_directories::GameDirectories;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::logging::game_log::GameLog;
use crate::run::game_exit::GameExit;
use crate::run::headless::game_run_console::GameRunConsole;
use crate::run::headless::game_run_import_definitions::GameRunImportDefinitions;
use crate::run::headless::game_run_validate_configs::GameRunValidateConfigs;
use crate::run::headless::game_run_verify::GameRunVerify;
use crate::run::windowed::game_run_windowed::GameRunWindowed;

/// The game's runs on a tree, each a type of its own, and what the game's description reads of what they are assembled
/// with.
pub(crate) struct GameRun;

impl GameRun {
  /// Runs what `run` asks until it ends, writing where `directories` say and logging through `log`.
  ///
  /// # Errors
  ///
  /// Returns the run's own error when it cannot run.
  pub(crate) fn run(run: &GameLaunchRun, directories: &GameDirectories, log: GameLog) -> XrfResult<GameExit> {
    match run {
      GameLaunchRun::Windowed(plan) => GameRunWindowed::new(plan, directories).run(log),
      GameLaunchRun::Verify { tree, replay } => GameRunVerify::run(tree, replay, directories),
      GameLaunchRun::Console(plan) => GameRunConsole::run_plan(plan, directories, log.levels),
      GameLaunchRun::ValidateConfigs { tree, is_json } => GameRunValidateConfigs::run(tree, *is_json),
      GameLaunchRun::ImportDefinitions {
        tree,
        directory,
        is_forced,
      } => GameRunImportDefinitions::run(tree, directory, *is_forced),
    }
  }

  /// Creates the console a windowed run is assembled with (`GameTools::create_console`), over tools state of its own:
  /// every system's commands and the tools', `log level` setting `log_levels`. It needs no game, window or data, so the
  /// game describes its console from it before anything starts.
  pub(crate) fn create_console(log_levels: Arc<LogLevels>) -> GameConsole {
    GameTools::default().create_console(log_levels)
  }

  /// The signatures of the reads a run's control endpoint answers (`GameTools::list_reads`), alike in every run.
  pub(crate) fn list_reads() -> Vec<CommandSignature> {
    GameTools::list_reads()
  }
}
