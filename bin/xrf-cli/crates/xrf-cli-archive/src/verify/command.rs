use std::path::PathBuf;
use std::time::Instant;

use clap::{ArgMatches, Command};
use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_cli_core::terminal::SourceReachability;
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_output::OutputOptions;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};
use xrf_vfs::{XrayArchiveSource, XrayPathCollision, XrayShadowingEntry};

use super::report::ArchiveVerifyReport;
use crate::list::ArchiveEntrySelection;

#[derive(Default)]
pub(crate) struct VerifyCommand;

impl VerifyCommand {
  /// Only check of this command: every payload the set names reads back.
  const CHECK: &'static str = "archive.payloads";
  /// Payload that was read but does not match its descriptor, which is judged content.
  const RULE_PAYLOAD: &'static str = "archive.payload";
  /// Payload that could not be read, which stops the sweep with the findings so far, or a set whose volumes do not
  /// open, which stops it before any entry.
  const RULE_READ: &'static str = "archive.read";

  /// Creates the finding for one entry.
  fn finding(rule: &'static str, name: &str, error: &XrfError) -> Finding {
    Finding::failure(RuleId::of_static(rule), Some(String::from(name)), error.to_string())
  }

  /// Reads every entry back and judges the outcomes in the set's order.
  pub(super) fn judge(
    project: &ArchiveProject,
    entries: &[&ArchiveFileDescriptor],
    output: &OutputOptions,
  ) -> (Status, Vec<Finding>) {
    // Every worker reads the shared volumes by position. Outcomes are judged in the set's order, so the findings match
    // a sequential sweep.
    let outcomes: Vec<XrfResult> = match project.open_volumes() {
      Ok(volumes) => entries
        .par_iter()
        .map(|entry| volumes.read_verified(entry).map(drop))
        .collect(),
      // A set that does not open has verified nothing, even when it names no entries.
      Err(error) => {
        return (
          Status::Error,
          vec![Finding::failure(
            RuleId::of_static(Self::RULE_READ),
            None,
            error.to_string(),
          )],
        );
      }
    };

    let mut findings: Vec<Finding> = Vec::new();

    for (entry, outcome) in entries.iter().zip(outcomes) {
      match outcome {
        Ok(_) => xrf_output::verbose!(output, "Verified {}", entry.name),
        // The sweep stops here, and the check ends in an error that carries the findings so far.
        Err(error @ XrfError::Io { .. }) => {
          findings.push(Self::finding(Self::RULE_READ, &entry.name, &error));

          return (Status::Error, findings);
        }
        Err(error) => findings.push(Self::finding(Self::RULE_PAYLOAD, &entry.name, &error)),
      }
    }

    let status: Status = if findings.is_empty() {
      Status::Passed
    } else {
      Status::Failed
    };

    (status, findings)
  }
}

impl GenericCommand for VerifyCommand {
  fn operation(&self) -> &'static str {
    "verify"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to an archive volume or a directory containing volumes")
  }

  fn declare(&self, command: Command) -> Command {
    JobsArgument::declare(
      command.about("Read every file of an archive and check that it decompresses to the contents its CRC describes"),
    )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let started_at: Instant = Instant::now();
    let path: &PathBuf = InputArgument::of(matches);
    let output: OutputOptions = context.get_output().clone();

    let project: ArchiveProject = ArchiveProject::new(path)?;
    let entries: Vec<&ArchiveFileDescriptor> = ArchiveEntrySelection::Files.select(&project);

    // Taken from the volumes this run read: mounting the path again would discover its own volumes, which can differ
    // from the set verified here.
    let (overrides, unreachable): (Vec<XrayShadowingEntry>, Vec<XrayPathCollision>) =
      XrayArchiveSource::describe_overrides_of(&project);

    let checked: usize = entries.len();
    let (status, findings): (Status, Vec<Finding>) = Self::judge(&project, &entries, &output);

    let report: Report = Report::new(vec![CheckReport::new(
      CheckId::of_static(Self::CHECK),
      status,
      Some(started_at.elapsed()),
      findings,
    )]);

    SourceReachability::print_overrides(&output, &overrides);
    SourceReachability::print_collisions(&output, &unreachable);
    ReportVerdict::print_findings(&output, &report);

    let subject: String = format!("Verification of {checked} archive file(s)");

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| ArchiveVerifyReport::new(checked, &overrides, unreachable, report.clone()))?;

    ReportVerdict::conclude(&output, &report, &subject)
  }
}
