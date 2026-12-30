use std::path::PathBuf;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_gamedata::{
  GamedataProject, GamedataProjectReadOptions, GamedataProjectVerifyOptions, GamedataRunPrinter,
  GamedataVerificationReport, GamedataVerificationType,
};
use xrf_cli_core::arguments::{EngineTargetArgument, InputArgument, JobsArgument, LtxDialectArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_cli_core::terminal::CliJob;
use xrf_fs::format_path;
use xrf_output::{OutputKind, OutputOptions};

use super::report::GamedataVerifyReport;

/// Number of most-read paths that `--trace-reads` names.
const HOTTEST_READ_PATHS_REPORTED: usize = 25;

#[derive(Default)]
pub(crate) struct VerifyCommand;

impl GenericCommand for VerifyCommand {
  fn operation(&self) -> &'static str {
    "verify"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the assembled gamedata root")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Check a whole gamedata directory",
        line: "xrf-cli xray-gamedata verify ./gamedata",
      },
      CommandExample {
        about: "Check it with half of the processor's threads and save a report",
        line: "xrf-cli xray-gamedata verify ./gamedata --jobs 50% --report ./report.json",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Verify an assembled gamedata tree")
      .arg(
        Arg::new("ignore")
          .help("Root entry to skip. Replaces the default list. Repeatable")
          .short('i')
          .long("ignore")
          .action(ArgAction::Append)
          .default_values(GamedataProjectReadOptions::DEFAULT_IGNORED)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("checks")
          .help("Checks to run, comma-separated or repeated. Every check by default")
          .long("checks")
          .action(ArgAction::Append)
          .value_delimiter(',')
          .value_parser(
            PossibleValuesParser::new(GamedataVerificationType::ALL.map(|check| check.to_string()))
              .try_map(|name| name.parse::<GamedataVerificationType>()),
          ),
      )
      .arg(
        Arg::new("strict")
          .help("Also validate the full contents of assets that are expensive to read")
          .long("strict")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("trace-reads")
          .help("Count every asset read, and report repeated reads against unique paths")
          .long("trace-reads")
          .action(ArgAction::SetTrue),
      );

    JobsArgument::declare(EngineTargetArgument::declare(LtxDialectArgument::declare(command)))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let root: PathBuf = InputArgument::of(matches).clone();

    let ignored: Vec<String> = matches
      .get_many::<String>("ignore")
      .map(|values| values.cloned().collect())
      .unwrap_or_default();

    let checks: Vec<GamedataVerificationType> = matches
      .get_many::<GamedataVerificationType>("checks")
      .map(|values| values.copied().collect())
      .unwrap_or_else(GamedataVerificationType::get_all);

    let output: OutputOptions = context.get_output().clone();
    let is_strict: bool = matches.get_flag("strict");

    let open_options: GamedataProjectReadOptions = GamedataProjectReadOptions {
      root: root.clone(),
      ignored,
      is_strict,
      is_tracing_reads: matches.get_flag("trace-reads"),
      dialect: LtxDialectArgument::of(matches),
      engine: EngineTargetArgument::of(matches),
    };

    // Created before the project opens, so the reported total covers mounting and indexing.
    let verify_options: GamedataProjectVerifyOptions = GamedataProjectVerifyOptions {
      listener: GamedataRunPrinter::new_listener(&output),
      // Errors print even in silent mode, so the listener alone does not say whether anyone follows the output.
      is_followed: output.is_visible(OutputKind::Info),
      is_strict,
      checks,
      job: CliJob::for_output(&output),
    };

    xrf_output::heading!(output, "Opening gamedata project");
    xrf_output::info!(
      output,
      "Root: {}, ignored: [{}]",
      format_path(&open_options.root),
      open_options.ignored.join(", "),
    );

    let project: GamedataProject = GamedataProject::open(&open_options)?;

    xrf_output::info!(output, "Engine: {}", project.get_engine().describe());

    let result: GamedataVerificationReport = project.verify(&verify_options)?;

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| {
      GamedataVerifyReport::new(
        &root,
        project.get_engine(),
        &result,
        project.skipped_mounts(),
        project.get_cache_stats(),
        project.get_read_trace_summary(HOTTEST_READ_PATHS_REPORTED),
      )
    })?;

    let report: xrf_report::Report = result.to_report();

    ReportVerdict::print_findings(&output, &report);
    xrf_output::info!(
      output,
      "Gamedata project checked in {}",
      xrf_units::format_duration(result.get_duration())
    );

    ReportVerdict::conclude(&output, &report, "Gamedata project")
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use clap::ArgMatches;
  use xray_gamedata::GamedataVerificationType;
  use xrf_cli_core::arguments::InputArgument;
  use xrf_cli_core::command::GenericCommand;

  use super::VerifyCommand;

  fn checks(arguments: &[&str]) -> Vec<GamedataVerificationType> {
    let matches: ArgMatches = VerifyCommand.init().try_get_matches_from(arguments).unwrap();

    matches
      .get_many::<GamedataVerificationType>("checks")
      .unwrap()
      .copied()
      .collect()
  }

  #[test]
  fn reads_checks_comma_separated_or_repeated() {
    let expected: Vec<GamedataVerificationType> =
      vec![GamedataVerificationType::Ltx, GamedataVerificationType::Animations];

    assert_eq!(checks(&["verify", "root", "--checks", "ltx,animations"]), expected);
    assert_eq!(
      checks(&["verify", "root", "--checks", "ltx", "--checks", "animations"]),
      expected
    );
  }

  /// The input after a set-valued option must stay the input rather than join the set.
  #[test]
  fn keeps_the_input_written_after_a_set_valued_option() {
    let matches: ArgMatches = VerifyCommand
      .init()
      .try_get_matches_from(["verify", "--ignore", ".git", "--checks", "ltx", "root"])
      .unwrap();

    assert_eq!(InputArgument::of(&matches), &PathBuf::from("root"));
    assert_eq!(
      matches.get_many::<String>("ignore").unwrap().collect::<Vec<_>>(),
      vec![".git"]
    );
  }
}
