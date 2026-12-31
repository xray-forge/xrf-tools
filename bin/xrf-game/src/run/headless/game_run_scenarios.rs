use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::Arc;

use xrf_build_info::build_info;
use xrf_error::XrfResult;
use xrf_game_server::{GameScenarioReport, GameScenarioRunner};
use xrf_job::ExecutionRequest;

use crate::directories::game_directories::GameDirectories;
use crate::launch::game_tree_options::GameTreeOptions;
use crate::run::game_exit::GameExit;

/// Scenarios played on a tree with no window (`run-scenarios`).
pub(crate) struct GameRunScenarios;

impl GameRunScenarios {
  /// Plays the scenarios `names` of the files at `paths` on `tree`, or every one without any, and prints only their
  /// reports on standard output: as text each once it ends, or together as JSON when `is_json`.
  ///
  /// # Errors
  ///
  /// Returns an error as [`GameScenarioRunner::open`] and [`GameScenarioRunner::select`] do, and for an output that
  /// cannot be written.
  pub(crate) fn run(
    tree: &GameTreeOptions,
    paths: &[PathBuf],
    names: &[String],
    is_json: bool,
    directories: &GameDirectories,
  ) -> XrfResult<GameExit> {
    let runner: GameScenarioRunner = GameScenarioRunner::open(
      &tree.read_root()?,
      paths,
      directories.open_cache(tree.is_caching).as_ref(),
      Arc::new(ExecutionRequest::Auto.resolve().build_pool()?),
      build_info!(),
    )?;
    let mut output = io::stdout().lock();
    let mut reports: Vec<GameScenarioReport> = Vec::new();

    for name in runner.select(names)? {
      let report: GameScenarioReport = runner.run(&name);

      if !is_json {
        writeln!(output, "{report}")?;
      }

      reports.push(report);
    }

    if is_json {
      serde_json::to_writer_pretty(&mut output, &reports).map_err(io::Error::from)?;
      writeln!(output)?;
    }

    Ok(Self::judge(&reports))
  }

  /// Returns the exit of `reports`: success when every scenario passed, else [`GameExit::FAILED_SCENARIO_CODE`].
  pub(crate) fn judge(reports: &[GameScenarioReport]) -> GameExit {
    let failed: usize = reports.iter().filter(|report| !report.is_passed).count();

    if failed == 0 {
      GameExit::new(
        GameExit::SUCCESS_CODE,
        format!("all {} scenarios passed", reports.len()),
      )
    } else {
      GameExit::new(
        GameExit::FAILED_SCENARIO_CODE,
        format!("{failed} of {} scenarios failed", reports.len()),
      )
    }
  }
}
