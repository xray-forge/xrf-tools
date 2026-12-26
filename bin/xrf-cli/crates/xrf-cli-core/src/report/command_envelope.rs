use std::io::{self, Write};
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use xrf_build_info::BuildInfo;
use xrf_error::XrfError;
use xrf_fs::{StagedFile, format_path};
use xrf_job::ExecutionPlan;

use crate::command::{CommandError, CommandResult};
use crate::report::{CommandBuild, CommandExecution, ReportDestination};

/// JSON report of one command run.
///
/// `exitCode` is the verdict: 0 success, 1 a run that could not finish, 3 a failed check. A usage error, exit code 2,
/// writes no report.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandEnvelope {
  /// Build of the binary that ran.
  build: CommandBuild,
  /// Command path as dispatched, such as `["archive", "pack"]`.
  command: Vec<String>,
  #[serde(with = "xrf_units::duration_ms")]
  duration: Duration,
  /// Reason the run could not finish; absent from a finished run, a failed check included, whose result tells the
  /// failure.
  #[serde(skip_serializing_if = "Option::is_none")]
  error: Option<String>,
  execution: CommandExecution,
  exit_code: u8,
  /// Result the command deposited; absent when it failed before judging anything.
  #[serde(skip_serializing_if = "Option::is_none")]
  result: Option<Value>,
}

impl CommandEnvelope {
  /// Creates the envelope of a run of `command` that ended in `outcome` after `duration`.
  pub fn new(
    build: &BuildInfo,
    command: Vec<String>,
    outcome: &CommandResult,
    duration: Duration,
    execution: &ExecutionPlan,
    result: Option<Value>,
  ) -> Self {
    Self {
      build: CommandBuild::from(build),
      command,
      duration,
      error: match outcome {
        Err(error @ CommandError::Execution(_)) => Some(error.message()),
        Ok(()) | Err(CommandError::CheckFailed { .. }) => None,
      },
      execution: CommandExecution::from(execution),
      exit_code: outcome.as_ref().err().map_or(0, CommandError::exit_code),
      result,
    }
  }

  /// Writes the envelope to its destination.
  ///
  /// # Errors
  ///
  /// Returns an error when the report cannot be written, which fails the run, so a CI job never reads an old report as
  /// the new one.
  pub fn publish(&self, destination: &ReportDestination) -> CommandResult {
    match destination {
      ReportDestination::None => Ok(()),
      ReportDestination::Stdout => {
        // One compact line, for line-oriented consumers and logs.
        let document: Vec<u8> = serde_json::to_vec(self)?;

        Self::write_to_stdout(&document).map_err(|error| {
          CommandError::from(XrfError::io(
            format!("Failed to write the report to stdout: {error}"),
            error.kind(),
          ))
        })
      }
      ReportDestination::File(path) => {
        // A text file ends with a newline.
        let mut document: Vec<u8> = serde_json::to_vec_pretty(self)?;

        document.push(b'\n');

        StagedFile::write(path, &document).map_err(|error| {
          CommandError::from(XrfError::io(
            format!("Failed to write the report to '{}': {error}", format_path(path)),
            error.kind(),
          ))
        })
      }
    }
  }

  fn write_to_stdout(document: &[u8]) -> io::Result<()> {
    let mut stdout: io::StdoutLock<'_> = io::stdout().lock();

    stdout.write_all(document)?;
    stdout.write_all(b"\n")?;
    stdout.flush()
  }
}
