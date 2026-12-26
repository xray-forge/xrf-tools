use std::marker::PhantomData;
use std::path::PathBuf;
use std::time::Instant;

use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{format_path, format_portable_path};
use xrf_output::OutputOptions;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};

use crate::arguments::InputArgument;
use crate::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use crate::packed_file::{PackedFileFormat, PackedFileVerifyReport};
use crate::report::ReportVerdict;

/// Verifies that a packed file or its unpacked directory can be read.
pub struct VerifyCommand<F>(PhantomData<F>);

impl<F> Default for VerifyCommand<F> {
  fn default() -> Self {
    Self(PhantomData)
  }
}

impl<F> VerifyCommand<F> {
  const UNPACKED: &'static str = "unpacked";
}

impl<F: PackedFileFormat> GenericCommand for VerifyCommand<F> {
  fn operation(&self) -> &'static str {
    "verify"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path(format!(
      "Packed {}, or its unpacked directory with --unpacked",
      F::FILE_NAME
    ))
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about(format!("Verify that a {} can be read", F::FILE_NAME))
      .arg(
        Arg::new(Self::UNPACKED)
          .help(format!("Read the path as an unpacked {} directory", F::NOUN))
          .short('u')
          .long(Self::UNPACKED)
          .action(ArgAction::SetTrue),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);
    let is_unpacked: bool = matches.get_flag(Self::UNPACKED);
    let output: OutputOptions = context.get_output().clone();
    let started_at: Instant = Instant::now();

    xrf_output::info!(output, "Verifying {} {}", F::NOUN, format_path(path));

    let read: XrfResult<F::File> = if is_unpacked { F::import(path) } else { F::read(path) };
    let findings: Vec<Finding> = match read {
      Ok(_) => Vec::new(),
      // An IO failure judged nothing, so it is an execution failure without a report; only judged content fails the
      // check.
      Err(error @ XrfError::Io { .. }) => return Err(error.into()),
      Err(error) => vec![Finding::failure(
        RuleId::of_static(F::READ_CHECK),
        Some(format_portable_path(path)),
        error.to_string(),
      )],
    };
    let report: Report = Report::new(vec![CheckReport::new(
      CheckId::of_static(F::READ_CHECK),
      Status::from_is_valid(findings.is_empty()),
      Some(started_at.elapsed()),
      findings,
    )]);

    ReportVerdict::print_findings(&output, &report);

    // Deposited before the verdict is returned, so the report names what was wrong.
    context.set_result(|| PackedFileVerifyReport::new(path, report.clone()))?;

    ReportVerdict::conclude(&output, &report, &format!("Verification of {}", format_path(path)))
  }
}
