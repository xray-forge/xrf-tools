use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_asset_pipeline::{GamedataDecompileOptions, GamedataDecompileResult, GamedataDecompiler};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_fs::format_path;
use xrf_output::OutputOptions;
use xrf_vfs::{XrayLogicalPath, XraySearch, XraySearchPlan};

use crate::asset_pattern_argument::AssetPatternArgument;
use crate::findings_printer::FindingsPrinter;

/// Decompiles a whole gamedata into the rawdata `xray-gamedata compile` builds it back from.
#[derive(Default)]
pub(crate) struct DecompileCommand;

impl GenericCommand for DecompileCommand {
  fn operation(&self) -> &'static str {
    "decompile"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path(
      "Path to a gamedata tree, or to a game installation, whose archives are read with its loose \
      files",
    )
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Decompile a whole gamedata into rawdata, and record what was written in rawdata.xrf.json. A repeated run \
          updates the files that nobody changed since and refuses the changed ones",
      )
      .arg(
        Arg::new("dest")
          .help("Rawdata directory to write, either new or written by an earlier decompile")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("force")
          .help(
            "File to overwrite even if it changed since it was decompiled, such as configs/system.ltx. particles.xr \
              stands for every file of its directory. Repeatable",
          )
          .long("force")
          .value_name("FILE")
          .action(ArgAction::Append)
          .value_parser(|path: &str| XrayLogicalPath::new(path)),
      );

    JobsArgument::declare(AssetPatternArgument::KEEP.declare(
      AssetPatternArgument::EXCLUDE.declare(
        command,
        "Files to leave out of the rawdata. The choice of the last decompile into it by default",
      ),
      "Files to keep compiled instead of turning them into sources. A level is kept whole if its scene \
       would produce a named file. The choice of the last decompile into it by default",
    ))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let source: &PathBuf = InputArgument::of(matches);
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("the destination is required");
    let output: OutputOptions = context.get_output().clone();
    let gamedata: XraySearch = XraySearchPlan::new().with_root("gamedata", source)?.open()?;
    let result: GamedataDecompileResult = GamedataDecompiler::decompile_opt(
      &gamedata,
      destination,
      &GamedataDecompileOptions {
        job: CliJob::for_output(&output),
        tool: context.get_build().get_tool_version(),
        excluded: AssetPatternArgument::EXCLUDE.of(matches),
        kept: AssetPatternArgument::KEEP.of(matches),
        forced: matches
          .get_many::<XrayLogicalPath>("force")
          .map(|paths| paths.cloned().collect())
          .unwrap_or_default(),
      },
    )?;

    FindingsPrinter::print_refusals(&output, &result.refused);
    FindingsPrinter::print(
      &output,
      "with a part their sources do not give back",
      &result.incomplete,
    );
    FindingsPrinter::print(
      &output,
      "of the rawdata an earlier decompile wrote and this one does not, to be deleted if they go",
      &result.orphans,
    );

    for file in &result.unconverted {
      xrf_output::info!(output, "Not held as its sources, {file}");
    }

    if !result.edited.is_empty() {
      xrf_output::info!(
        output,
        "{} file(s) changed since they were decompiled were left as they are",
        result.edited.len()
      );
    }

    xrf_output::success!(
      output,
      "Decompiled {} into {}: {} file(s) written, {} unchanged, {} excluded",
      format_path(source),
      format_path(destination),
      result.count_written(),
      result.count_unchanged(),
      result.excluded
    );
    context.set_result(|| &result)?;

    FindingsPrinter::conclude(result.count_findings())
  }
}
