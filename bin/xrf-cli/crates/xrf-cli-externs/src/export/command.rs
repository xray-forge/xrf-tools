use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Instant;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_error::XrfError;
use xrf_externs::{ExternFormat, ExternManifestParser, ParsedExternManifest};
use xrf_fs::{WrittenFiles, format_path};
use xrf_output::OutputOptions;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};
use xrf_text::LineEndings;

use super::externs_check_report::ExternsCheckReport;
use super::report::ExternsExportReport;

/// Generates an extern manifest from TypeScript declarations, or verifies an existing one.
#[derive(Default)]
pub(crate) struct ExportCommand;

impl GenericCommand for ExportCommand {
  fn operation(&self) -> &'static str {
    "export"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Root directory of the TypeScript declaration sources")
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about("Export TypeScript extern declarations as JSON, XML, or HTML")
      .arg(
        Arg::new("dest")
          .help("File to write, or to verify with --check")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("check")
          .help("Verify the file against the declarations without writing it")
          .short('c')
          .long("check")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("format")
          .help("Format of the file. Taken from its extension by default")
          .long("format")
          .value_parser(ExternFormat::NAMES),
      )
      .arg(
        Arg::new("line-endings")
          .help("Line endings to write instead of the default")
          .long("line-endings")
          .value_parser(["lf", "crlf"]),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite an existing file. Without it, an existing file stops the run before a declaration is read")
          .short('f')
          .long("force")
          .conflicts_with("check")
          .action(ArgAction::SetTrue),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let declarations_root: &PathBuf = InputArgument::of(matches);
    let path: &PathBuf = matches.get_one("dest").expect("Expected an artifact path");

    let line_endings: Option<LineEndings> = matches
      .get_one::<String>("line-endings")
      .map(|value: &String| LineEndings::from_str(value))
      .transpose()?;

    let output: OutputOptions = context.get_output().clone();
    let format: ExternFormat = Self::resolve_format(matches, path)?;

    if matches.get_flag("check") {
      return Self::check_artifact(context, declarations_root, path, format, line_endings);
    }

    WrittenFiles::of_path(path).ensure_free(matches.get_flag("force"))?;

    // Writing judges nothing, so invalid declarations are an execution failure.
    let parsed: ParsedExternManifest = ExternManifestParser::parse_directory(declarations_root)?;
    let externs: usize = parsed.manifest.exports.len();

    parsed.manifest.write(path, format, line_endings)?;

    xrf_output::success!(output, "Exported {externs} externs to '{}'.", format_path(path));

    context.set_result(|| ExternsExportReport::new(declarations_root, path, format, externs))
  }
}

impl ExportCommand {
  /// Only check of `--check`: the artifact still describes the declarations.
  const CHECK: &'static str = "externs.artifact";
  /// Declarations that did not parse, so nothing was compared.
  const RULE_DECLARATIONS: &'static str = "externs.declarations";
  /// Artifact that does not parse as its format, or no longer matches the declarations.
  const RULE_ARTIFACT: &'static str = "externs.artifact";

  /// Judges an artifact against the declarations it describes.
  ///
  /// Declarations are judged content too: a malformed tree, a declaration without a readable contract, or a name
  /// declared twice is a finding. Only an input that cannot be read is an execution failure.
  fn check_artifact(
    context: &mut CommandContext,
    declarations_root: &Path,
    path: &Path,
    format: ExternFormat,
    line_endings: Option<LineEndings>,
  ) -> CommandResult {
    let output: OutputOptions = context.get_output().clone();
    let started_at: Instant = Instant::now();

    let (externs, finding): (usize, Option<Finding>) = match ExternManifestParser::parse_directory(declarations_root) {
      Err(error @ XrfError::Io { .. }) => return Err(error.into()),
      // Declarations that did not parse export nothing.
      Err(error) => (
        0,
        Some(Self::finding(Self::RULE_DECLARATIONS, declarations_root, &error)),
      ),
      Ok(parsed) => {
        let externs: usize = parsed.manifest.exports.len();

        match parsed.manifest.verify_artifact(path, format, line_endings) {
          Ok(()) => (externs, None),
          Err(error @ XrfError::Io { .. }) => return Err(error.into()),
          Err(error) => (externs, Some(Self::finding(Self::RULE_ARTIFACT, path, &error))),
        }
      }
    };
    let findings: Vec<Finding> = finding.into_iter().collect();
    let report: Report = Report::new(vec![CheckReport::new(
      CheckId::of_static(Self::CHECK),
      Status::from_is_valid(findings.is_empty()),
      Some(started_at.elapsed()),
      findings,
    )]);

    ReportVerdict::print_findings(&output, &report);

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| ExternsCheckReport::new(declarations_root, path, format, externs, report.clone()))?;

    ReportVerdict::conclude(
      &output,
      &report,
      &format!("Extern artifact '{}' against {externs} declarations", format_path(path)),
    )
  }

  /// Creates the finding for the declarations or the artifact at `subject`.
  fn finding(rule: &'static str, subject: &Path, error: &XrfError) -> Finding {
    Finding::failure(
      RuleId::of_static(rule),
      Some(xrf_fs::format_portable_path(subject)),
      error.to_string(),
    )
  }

  /// Returns the format given with `--format`, or the one of the artifact's extension.
  fn resolve_format(matches: &ArgMatches, path: &Path) -> Result<ExternFormat, XrfError> {
    match matches.get_one::<String>("format") {
      Some(value) => ExternFormat::from_str(value),
      None => ExternFormat::from_extension(path),
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use clap::ArgMatches;
  use xrf_cli_core::command::GenericCommand;
  use xrf_externs::ExternFormat;

  use super::ExportCommand;

  fn parse(arguments: &[&str]) -> ArgMatches {
    ExportCommand.init().try_get_matches_from(arguments).unwrap()
  }

  #[test]
  fn infers_the_format_from_the_extension_in_both_modes() {
    for arguments in [
      ["export", "declarations", "-d", "extern.xml"].as_slice(),
      ["export", "declarations", "-d", "extern.xml", "--check"].as_slice(),
    ] {
      assert_eq!(
        ExportCommand::resolve_format(&parse(arguments), &PathBuf::from("extern.xml")).unwrap(),
        ExternFormat::Xml
      );
    }
  }

  #[test]
  fn takes_an_explicit_format_over_the_extension() {
    let matches: ArgMatches = parse(&["export", "declarations", "-d", "extern.txt", "--format", "json"]);

    assert_eq!(
      ExportCommand::resolve_format(&matches, &PathBuf::from("extern.txt")).unwrap(),
      ExternFormat::Json
    );
  }
}
