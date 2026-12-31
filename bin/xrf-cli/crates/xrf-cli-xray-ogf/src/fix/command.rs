use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{EditForceArgument, InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfError;
use xrf_output::OutputOptions;

use crate::fix::ogf_fixer::OgfFixer;
use crate::fix::report::OgfFixReport;

#[derive(Default)]
pub(crate) struct FixCommand;

impl GenericCommand for FixCommand {
  fn operation(&self) -> &'static str {
    "fix"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to an OGF file, or to a directory of them")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Rewrite OGF visuals into well-formed bytes without changing anything the engine reads")
      .arg(
        Arg::new("dest")
          .help("Path of the OGF file to write. The source file by default. Not allowed for a directory")
          .short('d')
          .long("dest")
          .required(false)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("dry-run")
          .help("Report the changes and the number of dropped bytes without writing any file")
          .long("dry-run")
          .action(ArgAction::SetTrue),
      );

    JobsArgument::declare(EditForceArgument::declare(command))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);
    let destination: Option<&Path> = matches.get_one::<PathBuf>("dest").map(PathBuf::as_path);
    let is_dry_run: bool = matches.get_flag("dry-run");

    // The fixer refuses any destination for a directory, which `--force` would not help.
    if let Some(destination) = destination
      && !path.is_dir()
    {
      EditForceArgument::ensure_free(matches, path, destination)?;
    }

    let output: OutputOptions = context.get_output().clone();

    let report: OgfFixReport = OgfFixer::new(&output, is_dry_run).fix(path, destination)?;

    Self::report_summary(&output, &report);

    // Set before the failure becomes an outcome, so a partly failed run still reports what it fixed and why the rest
    // failed.
    context.set_result(|| &report)?;

    if !report.findings.is_empty() {
      return Err(
        XrfError::invalid(format!(
          "Failed to fix {} of {} ogf visual(s)",
          report.findings.len(),
          report.checked
        ))
        .into(),
      );
    }

    Ok(())
  }
}

impl FixCommand {
  fn report_summary(output: &OutputOptions, report: &OgfFixReport) {
    if report.is_dry_run {
      xrf_output::info!(
        output,
        "Dry run, nothing written: {} of {} visual(s) would be normalized, {} bytes discarded, {} unchanged, {} failed",
        report.files.len(),
        report.checked,
        report.discarded_size(),
        report.unchanged,
        report.findings.len()
      );
    } else {
      xrf_output::info!(
        output,
        "Normalized {} of {} visual(s), {} bytes discarded, {} unchanged, {} failed",
        report.files.len(),
        report.checked,
        report.discarded_size(),
        report.unchanged,
        report.findings.len()
      );
    }
  }
}
