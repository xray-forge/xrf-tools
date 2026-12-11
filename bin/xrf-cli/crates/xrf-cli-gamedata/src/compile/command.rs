use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_asset_pipeline::{GamedataCompileOptions, GamedataCompileResult, GamedataCompiler, GamedataProfile};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::bundled_library::BundledLibrary;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use crate::findings_printer::FindingsPrinter;

/// Compiles a whole rawdata tree into the gamedata the game loads.
#[derive(Default)]
pub(crate) struct CompileCommand;

impl GenericCommand for CompileCommand {
  fn operation(&self) -> &'static str {
    "compile"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the rawdata, as gamedata decompile wrote it")
  }

  fn declare(&self, command: Command) -> Command {
    JobsArgument::declare(
      command
        .about(
          "Compile a whole rawdata into gamedata, with a build.xrf.json record of what each file was built from. Only \
           files whose bytes change are written",
        )
        .arg(
          Arg::new("dest")
            .help("Directory of the gamedata to write: a new one, or one an earlier compile wrote")
            .short('d')
            .long("dest")
            .required(true)
            .value_parser(value_parser!(PathBuf)),
        )
        .arg(
          Arg::new("profile")
            .help(
              "How finely levels are lit: release as their scenes ask, building everything, or dev by a quick estimate, \
               leaving what is up to date since the last dev compile. A gamedata compiled with one takes no other",
            )
            .long("profile")
            .default_value(GamedataProfile::default().as_str())
            .value_parser(GamedataProfile::ALL.map(GamedataProfile::as_str).to_vec()),
        )
        .arg(
          Arg::new("clean")
            .help("Delete the files of the gamedata no file of the rawdata gives, rather than name them")
            .long("clean")
            .action(ArgAction::SetTrue),
        ),
    )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let source: &PathBuf = InputArgument::of(matches);
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("the destination is required");
    let output: OutputOptions = context.get_output().clone();
    let result: GamedataCompileResult = GamedataCompiler::compile_opt(
      source,
      destination,
      &GamedataCompileOptions {
        job: CliJob::for_output(&output),
        tool: context.get_build().get_tool_version(),
        profile: matches
          .get_one::<String>("profile")
          .and_then(|profile| GamedataProfile::from_name(profile))
          .unwrap_or_default(),
        clean: matches.get_flag("clean"),
        dxc: BundledLibrary::find_dxc(),
      },
    )?;

    FindingsPrinter::print_refusals(&output, &result.refused);
    FindingsPrinter::print(&output, "compiled without a part of their sources", &result.incomplete);
    FindingsPrinter::print(
      &output,
      "of the gamedata no file of the rawdata gives, which --clean deletes",
      &result.orphans,
    );

    for path in &result.removed {
      xrf_output::info!(output, "Deleted {path}, which no file of the rawdata gives");
    }

    xrf_output::success!(
      output,
      "Compiled {} into {}: {} file(s) written, {} unchanged, {} up to date",
      format_path(source),
      format_path(destination),
      result.count_written(),
      result.count_unchanged(),
      result.count_current()
    );
    context.set_result(|| &result)?;

    FindingsPrinter::conclude(result.count_findings())
  }
}
