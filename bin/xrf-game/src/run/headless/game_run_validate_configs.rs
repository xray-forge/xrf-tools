use std::io::{self, Write};

use xrf_error::XrfResult;
use xrf_game_server::{GameConfigsValidator, GameFileSystem};
use xrf_report::{Report, Status};

use crate::launch::game_tree_options::GameTreeOptions;
use crate::run::game_exit::GameExit;

/// The check of a tree's configs with no game (`validate-configs`).
pub(crate) struct GameRunValidateConfigs;

impl GameRunValidateConfigs {
  /// Checks the configs of `tree`, printing the report on standard output, which carries nothing else, as JSON when
  /// `is_json`.
  ///
  /// # Errors
  ///
  /// Returns an error for a tree that does not mount or holds no configs, or an output that cannot be written.
  pub(crate) fn run(tree: &GameTreeOptions, is_json: bool) -> XrfResult<GameExit> {
    let report: Report = GameConfigsValidator::validate(&GameFileSystem::mount(&tree.read_root()?)?)?;

    Self::write_report(&report, &mut io::stdout().lock(), is_json)?;

    Ok(Self::judge(&report))
  }

  /// Returns the exit of the checks `report` holds: a success where none failed, warnings aside, else
  /// [`GameExit::INVALID_CONFIGS_CODE`].
  pub(crate) fn judge(report: &Report) -> GameExit {
    if report.status() == Status::Passed {
      GameExit::new(GameExit::SUCCESS_CODE, "the configs are valid")
    } else {
      GameExit::new(GameExit::INVALID_CONFIGS_CODE, "the configs failed a check")
    }
  }

  /// Writes `report` to `output`: as JSON when `is_json`, else each finding on a line as a compiler writes it
  /// (`file:line: severity: message`), then each check's verdict and time.
  ///
  /// # Errors
  ///
  /// Returns an error when the output cannot be written.
  pub(crate) fn write_report(report: &Report, output: &mut impl Write, is_json: bool) -> io::Result<()> {
    if is_json {
      serde_json::to_writer_pretty(&mut *output, report)?;

      return writeln!(output);
    }

    for finding in report.checks().iter().flat_map(|check| check.findings()) {
      if let Some(subject) = finding.subject() {
        write!(output, "{subject}: ")?;
      }

      writeln!(output, "{}: {}", finding.severity(), finding.message())?;
    }

    for check in report.checks() {
      let failures: usize = check.findings().iter().filter(|finding| finding.is_failure()).count();

      write!(
        output,
        "{}: {}, {failures} failures, {} warnings",
        check.id().as_str(),
        check.status(),
        check.findings().len() - failures
      )?;

      if let Some(duration) = check.duration() {
        write!(output, ", {duration:.1?}")?;
      }

      writeln!(output)?;
    }

    Ok(())
  }
}
