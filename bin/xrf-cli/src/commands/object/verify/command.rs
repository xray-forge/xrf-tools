use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_editable_object::EditableObjectFile;
use xrf_error::XrfResult;
use xrf_ogf::OgfFile;
use xrf_output::OutputOptions;
use xrf_rawdata::{ObjectGeometryStats, ObjectVerification, ObjectVerificationDurations, ObjectVerifier};
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};
use xrf_utils::format_path;

use crate::commands::object::verify::report::ObjectVerifyReport;
use crate::core::arguments::InputArgument;
use crate::core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use crate::core::report::ReportVerdict;

/// Compiles an SDK editable object in memory and checks the OGF against one it should stand in for, by what the
/// engine reads of it.
#[derive(Default)]
pub(crate) struct VerifyCommand;

impl GenericCommand for VerifyCommand {
  fn operation(&self) -> &'static str {
    "verify"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the .object to compile")
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about("Compile an SDK .object in memory and compare it with the OGF it should stand in for")
      .arg(
        Arg::new("ogf")
          .help("Path to the OGF the compile should stand in for, such as the one the object was exported to")
          .long("ogf")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let source: &PathBuf = InputArgument::of(matches);
    let reference: &PathBuf = matches.get_one::<PathBuf>("ogf").expect("the OGF is required");
    let output: OutputOptions = context.get_output().clone();

    xrf_output::info!(
      output,
      "Verifying {} against {}",
      format_path(source),
      format_path(reference)
    );

    let verification: ObjectVerification = Self::verify(source, reference)?;
    let report: Report = Self::report(&verification);
    let stats: &ObjectGeometryStats = &verification.stats;

    xrf_output::info!(
      output,
      "Children {} against {}; vertices matched {} of {} ({} more but for their normal); reference faces drawn {} of \
       {} ({} with two corners at one position)",
      stats.children,
      stats.reference_children,
      stats.vertices_matched,
      stats.vertices,
      stats.vertices_normal_only,
      stats.faces_matched,
      stats.reference_faces,
      stats.reference_flat_faces
    );
    ReportVerdict::print_findings(&output, &report);

    // Deposited before the verdict becomes an outcome, so a failing check still reports the findings that explain it.
    context.set_result(|| ObjectVerifyReport::new(stats, &report))?;

    ReportVerdict::conclude(&output, &report, "Verification of the object")
  }
}

impl VerifyCommand {
  fn verify(source: &Path, reference: &Path) -> XrfResult<ObjectVerification> {
    let object: EditableObjectFile = EditableObjectFile::read_from_path(&source)?;
    let reference: OgfFile = OgfFile::read_from_path(&reference)?;

    ObjectVerifier::verify(&object, &reference)
  }

  /// One check per area the engine reads, failed by any difference in it and timed by its own comparison.
  pub(crate) fn report(verification: &ObjectVerification) -> Report {
    let check = |id: &'static str, differences: &[String], duration: Duration| {
      CheckReport::new(
        CheckId::of_static(id),
        Status::from_is_valid(differences.is_empty()),
        Some(duration),
        differences
          .iter()
          .map(|difference| Finding::failure(RuleId::of_static(id), None, difference.clone()))
          .collect(),
      )
    };
    let durations: &ObjectVerificationDurations = &verification.durations;

    Report::new(vec![
      check("object.model", &verification.model, durations.model),
      check("object.skeleton", &verification.skeleton, durations.skeleton),
      check("object.motions", &verification.motions, durations.motions),
      check("object.geometry", &verification.geometry, durations.geometry),
    ])
  }
}
