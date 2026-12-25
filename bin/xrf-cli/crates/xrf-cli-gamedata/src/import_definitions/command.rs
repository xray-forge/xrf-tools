use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, LtxDialectArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_definition_import::DefinitionImport;
use xrf_fs::format_path;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_output::OutputOptions;
use xrf_vfs::{XraySearch, XraySearchPlan};

/// Writes the native game's definition files from a tree's X-Ray configs.
#[derive(Default)]
pub(crate) struct ImportDefinitionsCommand;

impl GenericCommand for ImportDefinitionsCommand {
  fn operation(&self) -> &'static str {
    "import-definitions"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to a gamedata tree, or to a game installation, its archives read with its loose files")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Write the native game's definition files from a tree's X-Ray configs: every inventory item, what \
         consumables do, armour, firearms and ammo. What the configs say that the definitions cannot is told. The \
         files are what to edit from then on",
      )
      .arg(
        Arg::new("dest")
          .help("Directory of the definitions to write, such as a tree's definitions")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("force")
          .help("Replace definition files already there, with whatever was edited in them")
          .long("force")
          .action(ArgAction::SetTrue),
      );

    LtxDialectArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let source: &PathBuf = InputArgument::of(matches);
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("the destination is required");
    let output: OutputOptions = context.get_output().clone();
    let gamedata: XraySearch = XraySearchPlan::new().with_root("gamedata", source)?.open()?;
    let configs: LtxProject = LtxProject::open_lean_at_search_opt(
      source,
      &gamedata,
      Some("configs"),
      LtxProjectOptions::default().with_dialect(LtxDialectArgument::of(matches)),
    )?;
    let import: DefinitionImport = DefinitionImport::read(&configs.system_ltx()?.ltx)?;

    import.write(destination, matches.get_flag("force"))?;

    for note in &import.notes {
      xrf_output::info!(output, "Note, {note}");
    }

    if import.files.is_empty() {
      xrf_output::info!(output, "{} has nothing to import", format_path(source));
    }

    for file in &import.files {
      xrf_output::success!(
        output,
        "Wrote {} definition(s) to {}",
        file.definitions,
        format_path(&destination.join(&file.path))
      );
    }

    context.set_result(|| &import)?;

    Ok(())
  }
}
