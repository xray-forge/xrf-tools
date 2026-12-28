use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xrf_game_presentation::{GameRunContext, GameRunInfo};

/// Facts of a run that its crash monitor needs for a report, sent while the run is well.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct GameCrashContext {
  /// Text of the run's report.
  pub(crate) run: String,
  pub(crate) process: u32,
  pub(crate) log_file: Option<PathBuf>,
  /// Settings file, which may not exist yet.
  pub(crate) settings_file: Option<PathBuf>,
  /// Directory of the crash reports; `None` without a writable own directory.
  pub(crate) reports: Option<PathBuf>,
}

impl GameCrashContext {
  pub(crate) fn of_run(run: &GameRunContext) -> Self {
    let info: &GameRunInfo = run.get_info();

    Self {
      run: run.create_report().to_string(),
      process: info.process,
      log_file: info.paths.log.clone(),
      settings_file: info.paths.settings.clone(),
      reports: info.paths.crashes.clone(),
    }
  }
}
