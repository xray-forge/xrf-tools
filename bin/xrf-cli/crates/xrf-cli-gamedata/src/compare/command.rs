use std::path::PathBuf;

use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_asset_pipeline::{GamedataCompareOptions, GamedataComparer, GamedataComparison};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_fs::format_path;
use xrf_output::OutputOptions;
use xrf_vfs::XraySearchPlan;

use crate::exclude_argument::ExcludeArgument;
use crate::findings_printer::FindingsPrinter;

/// Holds one gamedata to another, byte for byte.
#[derive(Default)]
pub(crate) struct CompareCommand;

impl GenericCommand for CompareCommand {
  fn operation(&self) -> &'static str {
    "compare"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to a gamedata tree or a game installation, such as a compiled gamedata")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Compare a gamedata with another, byte for byte. Build records and a repository's own files are no part of \
         either",
      )
      .arg(
        Arg::new("reference")
          .help("Path to the gamedata tree or game installation it is to be the same as")
          .long("reference")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      );

    JobsArgument::declare(ExcludeArgument::declare(command, "What to leave out of both"))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let gamedata: &PathBuf = InputArgument::of(matches);
    let reference: &PathBuf = matches
      .get_one::<PathBuf>("reference")
      .expect("the reference is required");
    let output: OutputOptions = context.get_output().clone();
    let result: GamedataComparison = GamedataComparer::compare_opt(
      &XraySearchPlan::new().with_root("gamedata", gamedata)?.open()?,
      &XraySearchPlan::new().with_root("reference", reference)?.open()?,
      &GamedataCompareOptions {
        job: CliJob::for_output(&output),
        excluded: ExcludeArgument::of(matches).unwrap_or_default(),
      },
    )?;

    FindingsPrinter::print(&output, "differ from the reference", &result.different);
    FindingsPrinter::print(&output, "only in the reference", &result.missing);
    FindingsPrinter::print(&output, "not in the reference", &result.extra);
    context.set_result(|| &result)?;

    if result.count_findings() == 0 {
      xrf_output::success!(
        output,
        "{} is the same as {}: {} file(s)",
        format_path(gamedata),
        format_path(reference),
        result.identical
      );
    } else {
      xrf_output::info!(output, "{} file(s) are the same", result.identical);
    }

    FindingsPrinter::conclude(result.count_findings())
  }
}
