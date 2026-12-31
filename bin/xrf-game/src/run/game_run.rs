use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_command::CommandSignature;
use xrf_game_presentation::{GameConsole, GameRunContext};
use xrf_game_tools::GameTools;
use xrf_logging::LogLevels;

use crate::directories::game_directories::GameDirectories;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::logging::game_log::GameLog;
use crate::run::game_exit::GameExit;
use crate::run::headless::game_run_console::GameRunConsole;
use crate::run::headless::game_run_import_xray_definitions::GameRunImportXrayDefinitions;
use crate::run::headless::game_run_scenarios::GameRunScenarios;
use crate::run::headless::game_run_time_to_kill::GameRunTimeToKill;
use crate::run::headless::game_run_validate_configs::GameRunValidateConfigs;
use crate::run::headless::game_run_verify::GameRunVerify;
use crate::run::windowed::game_run_windowed::GameRunWindowed;

/// Entry of every run on a tree, and of the console and reads that the game's description needs.
pub(crate) struct GameRun;

impl GameRun {
  /// Runs `run` until it ends, with its files in `directories` and its logging through `log`. A windowed run keeps
  /// `context` up to date.
  ///
  /// # Errors
  ///
  /// Returns the run's own error when it cannot run.
  pub(crate) fn run(
    run: &GameLaunchRun,
    directories: &GameDirectories,
    log: GameLog,
    context: Arc<GameRunContext>,
  ) -> XrfResult<GameExit> {
    match run {
      GameLaunchRun::Windowed(plan) => GameRunWindowed::new(plan, directories, context).run(log),
      GameLaunchRun::Verify { tree, replay } => GameRunVerify::run(tree, replay, directories),
      GameLaunchRun::Console(plan) => GameRunConsole::run_plan(plan, directories, log.levels),
      GameLaunchRun::RunScenarios {
        tree,
        paths,
        names,
        is_json,
      } => GameRunScenarios::run(tree, paths, names, *is_json, directories),
      GameLaunchRun::ValidateConfigs { tree, is_json } => GameRunValidateConfigs::run(tree, *is_json),
      GameLaunchRun::TimeToKill { tree, request, is_json } => GameRunTimeToKill::run(tree, request, *is_json),
      GameLaunchRun::ImportXrayDefinitions(plan) => GameRunImportXrayDefinitions::run(plan),
    }
  }

  /// Creates the console of a windowed run (`GameTools::create_console`) with every system's commands and the tools',
  /// where `log level` sets `log_levels`. It needs no game, window or data.
  pub(crate) fn create_console(log_levels: Arc<LogLevels>) -> GameConsole {
    GameTools::default().create_console(log_levels)
  }

  /// Returns the signatures of the control endpoint's reads (`GameTools::list_reads`), the same in every run.
  pub(crate) fn list_reads() -> Vec<CommandSignature> {
    GameTools::list_reads()
  }
}
