use std::path::PathBuf;

use clap::{Arg, ArgMatches, Command, value_parser};
use xray_asset_pipeline::{GamedataCompareOptions, GamedataComparer, GamedataComparison};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_fs::format_path;
use xrf_output::OutputOptions;
use xrf_vfs::XraySearchPlan;

use crate::asset_pattern_argument::AssetPatternArgument;
use crate::findings_printer::FindingsPrinter;

/// Compares two gamedata trees byte for byte, or by what the engine reads in files that two compiles may write
/// differently.
#[derive(Default)]
pub(crate) struct CompareCommand;

impl GenericCommand for CompareCommand {
  fn operation(&self) -> &'static str {
    "compare"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the gamedata tree or game installation to compare, such as a compiled gamedata")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Compare a gamedata tree with a reference, byte for byte. Models, game spawns and levels' AI maps, collision \
          and details are compared by what the engine reads, and levels' breakables by where their glass stands. \
          Reference files that the game never reads, such as a breakable part that nothing places, are counted \
          separately. Build records and a repository's own files are ignored",
      )
      .arg(
        Arg::new("reference")
          .help("Path to the reference gamedata tree or game installation")
          .long("reference")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      );

    JobsArgument::declare(AssetPatternArgument::EXCLUDE.declare(command, "Files to leave out of both sides"))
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
        excluded: AssetPatternArgument::EXCLUDE.of(matches).unwrap_or_default(),
      },
    )?;

    FindingsPrinter::print(&output, "differ from the reference", &result.different);
    FindingsPrinter::print(&output, "only in the reference", &result.missing);
    FindingsPrinter::print(&output, "not in the reference", &result.extra);
    context.set_result(|| &result)?;

    if result.equivalent > 0 {
      xrf_output::info!(
        output,
        "{} file(s) have other bytes, of which the engine reads the same",
        result.equivalent
      );
    }

    if !result.unread.is_empty() {
      xrf_output::info!(
        output,
        "{} file(s) only in the reference are never read by its game: breakable parts no breakable places",
        result.unread.len()
      );
    }

    if result.drawn_whole > 0 {
      xrf_output::info!(
        output,
        "{} of them are models drawn whole at any distance, where the reference's shed faces far away",
        result.drawn_whole
      );
    }

    if result.count_findings() == 0 {
      xrf_output::success!(
        output,
        "{} is the same as {}: {} file(s)",
        format_path(gamedata),
        format_path(reference),
        result.identical + result.equivalent
      );
    } else {
      xrf_output::info!(output, "{} file(s) are the same", result.identical + result.equivalent);
    }

    FindingsPrinter::conclude(result.count_findings())
  }
}
