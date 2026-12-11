use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_editable_object::EditableObjectFile;
use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_object_rawdata::{
  ObjectCompileOptions, ObjectGeometryStats, ObjectProvenance, ObjectVerification, ObjectVerificationDurations,
  ObjectVerifier,
};
use xrf_ogf::OgfFile;
use xrf_output::OutputOptions;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};

use crate::verify::report::ObjectVerifyReport;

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

    if verification.is_drawn_whole() {
      xrf_output::info!(
        output,
        "{} of the reference's children shed faces at a distance, where the compile draws every one",
        stats.reference_progressive_children
      );
    }

    ReportVerdict::print_findings(&output, &report);

    // Deposited before the verdict becomes an outcome, so a failing check still reports the findings that explain it.
    context.set_result(|| ObjectVerifyReport::new(stats, &report))?;

    ReportVerdict::conclude(&output, &report, "Verification of the object")
  }
}

impl VerifyCommand {
  fn verify(source: &Path, reference: &Path) -> XrfResult<ObjectVerification> {
    let object: EditableObjectFile = EditableObjectFile::read_from_path(&source)?;
    let options: ObjectCompileOptions =
      ObjectCompileOptions::following(ObjectProvenance::read_beside(source)?.as_ref());
    let reference: OgfFile = OgfFile::read_from_path(&reference)?;

    ObjectVerifier::verify(&object, &options, &reference)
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
