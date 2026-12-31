use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_omf::OmfFile;
use xrf_cli_core::arguments::{EditForceArgument, InputArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::host_walk::HostWalk;
use xrf_cli_core::report::ReportVerdict;
use xrf_cli_core::reports::FileConversionReport;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{format_path, format_portable_path};
use xrf_output::OutputOptions;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};
use xrf_units::format_duration;

use crate::repack::{OmfRepackOutcome, OmfRepackStatistics, OmfRepackVerifyReport};

#[derive(Default)]
pub(crate) struct RepackCommand;

impl GenericCommand for RepackCommand {
  fn operation(&self) -> &'static str {
    "repack"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the OMF file to repack, or with --verify to an OMF file or a directory of them")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Repack an OMF file, or verify that OMF files repack into the same bytes")
      .arg(
        Arg::new("dest")
          .help("Path of the repacked OMF file to write")
          .short('d')
          .long("dest")
          .required_unless_present("verify")
          .conflicts_with("verify")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("verify")
          .help("Compare the repacked bytes with the source instead of writing them")
          .long("verify")
          .action(ArgAction::SetTrue),
      );

    EditForceArgument::declare(command).mut_arg(EditForceArgument::NAME, |force| force.conflicts_with("verify"))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);

    if matches.get_flag("verify") {
      return Self::verify(context, path);
    }

    if path.is_dir() {
      return Err(XrfError::invalid("A directory of omf files is only verified: pass --verify").into());
    }

    let destination: &PathBuf = matches
      .get_one::<PathBuf>("dest")
      .expect("Expected a destination outside --verify");

    EditForceArgument::ensure_free(matches, path, destination)?;

    Self::repack_file(context, path, destination)
  }
}

impl RepackCommand {
  /// Only check of `--verify`: every OMF file serializes back into the bytes it was read from.
  const CHECK: &'static str = "omf.roundtrip";
  /// File that serializes into different bytes.
  const RULE_MISMATCH: &'static str = "omf.mismatch";
  /// File that was read but is not an OMF file the reader accepts.
  const RULE_MALFORMED: &'static str = "omf.malformed";
  /// File or directory that could not be read.
  const RULE_READ: &'static str = "omf.read";

  /// Verifies that the OMF file at `path`, or every one below it, serializes back into identical bytes.
  fn verify(context: &mut CommandContext, path: &Path) -> CommandResult {
    let output: OutputOptions = context.get_output().clone();
    let started_at: Instant = Instant::now();
    let mut statistics: OmfRepackStatistics = OmfRepackStatistics::default();
    let mut findings: Vec<Finding> = Vec::new();

    for file in HostWalk::files_with(path, XrayExtension::Omf) {
      let outcome: OmfRepackOutcome = match file {
        Ok(file) => Self::verify_single(&output, &file, &mut findings),
        // An unreadable directory fails the run, because its files were never judged.
        Err(error) => {
          findings.push(Self::finding(Self::RULE_READ, path, error.to_string()));

          OmfRepackOutcome::Failed
        }
      };

      statistics.register(outcome);
    }

    xrf_output::info!(
      output,
      "Repacked omf files, {}/{} byte identical, {} malformed, {} failed to read",
      statistics.identical(),
      statistics.checked(),
      statistics.malformed(),
      statistics.failed()
    );

    // A run that found no file judged nothing, which no check can report.
    if statistics.status() == Status::Skipped {
      return Err(XrfError::invalid(format!("No omf file found under {}", format_path(path))).into());
    }

    // A file that could not be read makes the check an error; a malformed or mismatched one fails it.
    let report: Report = Report::new(vec![CheckReport::new(
      CheckId::of_static(Self::CHECK),
      statistics.status(),
      Some(started_at.elapsed()),
      findings,
    )]);

    ReportVerdict::print_findings(&output, &report);

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| OmfRepackVerifyReport::new(statistics.checked(), report.clone()))?;

    ReportVerdict::conclude(&output, &report, "Omf repack verification")
  }

  /// Creates the finding for one file.
  fn finding(rule: &'static str, path: &Path, message: String) -> Finding {
    Finding::failure(RuleId::of_static(rule), Some(format_portable_path(path)), message)
  }

  /// Reads `path` and writes it repacked to `destination`.
  fn repack_file(context: &mut CommandContext, path: &Path, destination: &Path) -> CommandResult {
    let output: OutputOptions = context.get_output().clone();

    xrf_output::info!(
      output,
      "Repacking {} into {}",
      format_path(path),
      format_path(destination)
    );

    let started_at: Instant = Instant::now();
    let omf_file: OmfFile = OmfFile::read_from_path(&path)?;
    let read_duration: Duration = started_at.elapsed();

    omf_file.write_to_path(&destination)?;

    let write_duration: Duration = started_at.elapsed() - read_duration;

    xrf_output::success!(
      output,
      "Repacked {} in {}",
      format_path(destination),
      format_duration(started_at.elapsed())
    );

    context.set_result(|| FileConversionReport::new(path, destination, read_duration, write_duration))
  }

  /// Serializes one OMF file again and compares the result with its original bytes.
  fn verify_single(output: &OutputOptions, path: &Path, findings: &mut Vec<Finding>) -> OmfRepackOutcome {
    match Self::repack_into_buffer(path) {
      Ok((original, repacked)) if original == repacked => {
        xrf_output::verbose!(output, "Byte identical: {}", format_path(path));

        OmfRepackOutcome::Identical
      }
      Ok((original, repacked)) => {
        findings.push(Self::finding(
          Self::RULE_MISMATCH,
          path,
          format!(
            "Repacked bytes differ, {} bytes original, {} bytes repacked",
            original.len(),
            repacked.len()
          ),
        ));

        OmfRepackOutcome::Mismatched
      }
      // A file that could not be read is the run's failure; one the reader refused is judged content.
      Err(error @ XrfError::Io { .. }) => {
        findings.push(Self::finding(Self::RULE_READ, path, error.to_string()));

        OmfRepackOutcome::Failed
      }
      Err(error) => {
        findings.push(Self::finding(Self::RULE_MALFORMED, path, error.to_string()));

        OmfRepackOutcome::Malformed
      }
    }
  }

  /// Returns the bytes of one OMF file, and the bytes it serializes back into.
  fn repack_into_buffer(path: &Path) -> XrfResult<(Vec<u8>, Vec<u8>)> {
    let original: Vec<u8> = xrf_fs::read(path)?;
    let omf_file: OmfFile = OmfFile::read_from_bytes(original.clone())?;
    let mut repacked: Vec<u8> = Vec::with_capacity(original.len());

    omf_file.write_to(&mut repacked)?;

    Ok((original, repacked))
  }
}
