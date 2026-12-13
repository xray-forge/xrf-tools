use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_asset_pipeline::{
  AssetRule, GamedataCompileOptions, GamedataCompileResult, GamedataCompiler, GamedataProfile, GamedataTargets,
};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::bundled_library::BundledLibrary;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use crate::compile::timings_printer::TimingsPrinter;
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
          Arg::new("kinds")
            .help(
              "Build only the files of these rules, and what a game spawn among them is built from where it is stale; \
               comma-separated or repeated. The rest is left, and named stale where it is",
            )
            .long("kinds")
            .value_name("RULE")
            .action(ArgAction::Append)
            .value_delimiter(',')
            .value_parser(AssetRule::ALL.map(AssetRule::as_str).to_vec()),
        )
        .arg(
          Arg::new("levels")
            .help(
              "Build only these levels, by the names of their directories, each with every file in it; comma-separated \
               or repeated. The rest is left, and named stale where it is",
            )
            .long("levels")
            .value_name("NAME")
            .action(ArgAction::Append)
            .value_delimiter(','),
        )
        .arg(
          Arg::new("check")
            .help(
              "Build and write nothing: name what is stale, orphaned or refused against the gamedata's record, and \
               exit 3 where anything is",
            )
            .long("check")
            .action(ArgAction::SetTrue)
            .conflicts_with_all(["kinds", "levels", "clean"]),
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
        targets: GamedataTargets {
          rules: matches
            .get_many::<String>("kinds")
            .into_iter()
            .flatten()
            .filter_map(|name| AssetRule::from_name(name))
            .collect(),
          levels: matches
            .get_many::<String>("levels")
            .into_iter()
            .flatten()
            .cloned()
            .collect(),
        },
        clean: matches.get_flag("clean"),
        check: matches.get_flag("check"),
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
    FindingsPrinter::print(
      &output,
      "left stale, which a compile of everything builds",
      &result.stale,
    );

    for spawn in &result.replaced_spawns {
      xrf_output::warning!(
        output,
        "{spawn} was compiled anew: a game saved with the one before it does not load with it"
      );
    }

    for path in &result.removed {
      xrf_output::info!(output, "Deleted {path}, which no file of the rawdata gives");
    }

    TimingsPrinter::print(&output, &result.timings);

    if matches.get_flag("check") {
      xrf_output::success!(
        output,
        "Checked {} against {}: {} file(s) up to date",
        format_path(destination),
        format_path(source),
        result.count_current()
      );
    } else {
      xrf_output::success!(
        output,
        "Compiled {} into {}: {} file(s) written, {} unchanged, {} up to date",
        format_path(source),
        format_path(destination),
        result.count_written(),
        result.count_unchanged(),
        result.count_current()
      );
    }
    context.set_result(|| &result)?;

    FindingsPrinter::conclude(result.count_findings())
  }
}
