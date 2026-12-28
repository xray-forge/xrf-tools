use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xrf_game_presentation::{GameRunContext, GameRunInfo};

/// Facts of a run that its crash report needs. The run's monitor holds the last ones for a native crash.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameCrashContext {
  /// Whether a person watches the run, so that a dialog tells of its crash. Nobody would close one of a bridge's child
  /// or a scripted replay.
  pub is_attended: bool,
  /// Report of the run's context: its build, machine, launch, game, settings and files.
  pub run: String,
  /// Process id, also part of the run's log name.
  pub process: u32,
  /// The run's log file; `None` when the run logged to the console alone.
  pub log_file: Option<PathBuf>,
  /// Settings file, which may not exist yet.
  pub settings_file: Option<PathBuf>,
  /// Directory of the crash reports; `None` without a writable own directory.
  pub reports: Option<PathBuf>,
}

impl GameCrashContext {
  /// Reads the facts of `run` as they are now.
  pub(crate) fn of_run(run: &GameRunContext, is_attended: bool) -> Self {
    let info: &GameRunInfo = run.get_info();

    Self {
      is_attended,
      run: run.create_report().to_string(),
      process: info.process,
      log_file: info.paths.log.clone(),
      settings_file: info.paths.settings.clone(),
      reports: info.paths.crashes.clone(),
    }
  }
}
