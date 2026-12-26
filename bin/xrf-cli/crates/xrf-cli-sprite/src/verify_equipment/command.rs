use std::path::PathBuf;
use std::time::Instant;

use clap::{ArgMatches, Command};
use xrf_cli_core::arguments::{InputArgument, LtxDialectArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_error::XrfError;
use xrf_fs::format_portable_path;
use xrf_ltx::Ltx;
use xrf_output::OutputOptions;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};
use xrf_sprite::{EquipmentGridOverlap, EquipmentGridVerifier};

use crate::verify_equipment::SpriteVerifyEquipmentReport;

#[derive(Default)]
pub(crate) struct VerifyEquipmentCommand;

impl VerifyEquipmentCommand {
  /// Only check of this command: no two sections' icon rectangles share a cell.
  const CHECK: &'static str = "equipment.overlaps";
  /// Two sections whose rectangles share a cell.
  const RULE_OVERLAP: &'static str = "equipment.overlap";
  /// System LTX that does not parse, so nothing in it was checked.
  const RULE_LTX: &'static str = "equipment.ltx";

  /// Creates the finding for two overlapping rectangles: the pair is its subject, the shared cells its message.
  fn describe_finding(overlap: &EquipmentGridOverlap) -> Finding {
    Finding::failure(
      RuleId::of_static(Self::RULE_OVERLAP),
      Some(format!("{} / {}", overlap.first, overlap.second)),
      format!(
        "{} cell(s) shared, from {}:{}",
        overlap.overlapping_cells, overlap.cell.0, overlap.cell.1
      ),
    )
  }
}

impl GenericCommand for VerifyEquipmentCommand {
  fn operation(&self) -> &'static str {
    "verify-equipment"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the system LTX file, or to a root directory of LTX files")
  }

  fn declare(&self, command: Command) -> Command {
    LtxDialectArgument::declare(
      command.about("Check the inventory icon rectangles of an equipment sprite for overlaps"),
    )
  }

  /// Reports inventory icon rectangles that overlap, and fails when there are any.
  ///
  /// `pack-equipment` warns only when two sections write different art to the same slot. A rectangle widened into a
  /// neighbour's cells packs without a warning and overwrites it, so run this check before widening or moving an icon.
  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);

    let output: OutputOptions = context.get_output().clone();
    let started_at: Instant = Instant::now();

    // A system LTX that does not parse fails the check; one that cannot be read is an execution failure.
    let findings: Vec<Finding> = match Ltx::read_from_file_with_dialect(path, LtxDialectArgument::of(matches).as_ref())
    {
      Ok(ltx) => EquipmentGridVerifier::find_overlaps(&ltx)
        .iter()
        .map(Self::describe_finding)
        .collect(),
      Err(error @ XrfError::Io { .. }) => return Err(error.into()),
      Err(error) => vec![Finding::failure(
        RuleId::of_static(Self::RULE_LTX),
        Some(format_portable_path(path)),
        error.to_string(),
      )],
    };
    let report: Report = Report::new(vec![CheckReport::new(
      CheckId::of_static(Self::CHECK),
      Status::from_is_valid(findings.is_empty()),
      Some(started_at.elapsed()),
      findings,
    )]);

    ReportVerdict::print_findings(&output, &report);

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| SpriteVerifyEquipmentReport::new(path, report.clone()))?;

    ReportVerdict::conclude(&output, &report, "Inventory icon grid")
  }
}
