use std::path::PathBuf;
use std::sync::Arc;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_output::{OutputOptions, OutputVerbosity};

use crate::report::{ReportDestination, ReportingOptions};
use crate::terminal::TerminalOutput;

/// Verbosity and report flags of every command: `--silent`, `--verbose`, `--json` and `--report`.
///
/// They are global, declared once on the root. `-s` and `-v` are taken across the whole CLI, so a command needs another
/// letter for its own short flag; `--json` and `--report` have no short form.
pub struct ReportingArguments;

impl ReportingArguments {
  const SILENT: &'static str = "silent";
  const VERBOSE: &'static str = "verbose";
  const JSON: &'static str = "json";
  const REPORT: &'static str = "report";

  /// Declares the four flags on `command`, the root of the CLI.
  pub fn declare(command: Command) -> Command {
    command
      .arg(
        Arg::new(Self::SILENT)
          .help("Turn off logging")
          .short('s')
          .long(Self::SILENT)
          .global(true)
          .conflicts_with(Self::VERBOSE)
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new(Self::VERBOSE)
          .help("Turn on verbose logging")
          .short('v')
          .long(Self::VERBOSE)
          .global(true)
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new(Self::JSON)
          .help("Write the run's JSON report to stdout, moving human output to stderr")
          .long(Self::JSON)
          .global(true)
          .conflicts_with(Self::REPORT)
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new(Self::REPORT)
          .help("Write the run's JSON report to a file")
          .long(Self::REPORT)
          .global(true)
          .value_name("PATH")
          .num_args(1)
          .value_parser(value_parser!(PathBuf)),
      )
  }

  /// Returns the run's human output and report destination.
  pub fn of(matches: &ArgMatches) -> ReportingOptions {
    let destination: ReportDestination = Self::parse_destination(matches);
    let verbosity: OutputVerbosity =
      Self::get_verbosity(matches.get_flag(Self::SILENT), matches.get_flag(Self::VERBOSE));
    let output: OutputOptions = OutputOptions::new(
      Arc::new(TerminalOutput::new(destination.is_stdout_available())),
      verbosity,
    );

    ReportingOptions { destination, output }
  }

  /// Returns two flags given together that exclude each other, if any.
  ///
  /// Clap checks `conflicts_with` within one parse level only, so `xrf-cli -v archive info -s` passes it: one flag is
  /// on the root and the other on the operation. The caller reports the pair as a clap usage error.
  pub fn find_conflicting_selection(matches: &ArgMatches) -> Option<(&'static str, &'static str)> {
    if matches.get_flag(Self::SILENT) && matches.get_flag(Self::VERBOSE) {
      return Some(("--silent", "--verbose"));
    }

    if matches.get_flag(Self::JSON) && matches.get_one::<PathBuf>(Self::REPORT).is_some() {
      return Some(("--json", "--report <PATH>"));
    }

    None
  }

  /// Returns the report's destination; an incompatible pair is refused earlier.
  pub(super) fn parse_destination(matches: &ArgMatches) -> ReportDestination {
    if matches.get_flag(Self::JSON) {
      ReportDestination::Stdout
    } else {
      matches
        .get_one::<PathBuf>(Self::REPORT)
        .map_or(ReportDestination::None, |path| ReportDestination::File(path.clone()))
    }
  }

  /// Returns the verbosity of the flags; silent wins, though [`Self::find_conflicting_selection`] refuses both
  /// together.
  pub(super) fn get_verbosity(is_silent: bool, is_verbose: bool) -> OutputVerbosity {
    match (is_silent, is_verbose) {
      (true, _) => OutputVerbosity::Silent,
      (false, true) => OutputVerbosity::Verbose,
      (false, false) => OutputVerbosity::Normal,
    }
  }
}
