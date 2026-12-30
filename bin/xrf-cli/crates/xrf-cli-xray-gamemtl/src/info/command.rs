use clap::{ArgMatches, Command};
use xray_gamemtl::GameMtlFile;
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use super::report::GameMtlInfoReport;
use crate::gamemtl_file_input::GameMtlFileInput;

#[derive(Default)]
pub(crate) struct InfoCommand;

impl GenericCommand for InfoCommand {
  fn operation(&self) -> &'static str {
    "info"
  }

  fn input(&self) -> CommandInput {
    GameMtlFileInput::input()
  }

  fn declare(&self, command: Command) -> Command {
    command.about("Print the contents of a game material library")
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let output: OutputOptions = context.get_output().clone();

    xrf_output::info!(
      output,
      "Read game material library {}",
      format_path(InputArgument::of(matches))
    );

    let file: GameMtlFile = GameMtlFileInput::open(matches)?;

    xrf_output::info!(output, "Game material library information:");

    xrf_output::info!(output, "Version: {}", file.version);
    xrf_output::info!(output, "Game: {}", file.get_game_version());
    xrf_output::info!(
      output,
      "Materials count: {}, dynamic: {}",
      file.materials.len(),
      file.get_dynamic_materials_count()
    );
    xrf_output::info!(
      output,
      "Pairs count: {}, inheriting: {}",
      file.pairs.len(),
      file.get_inheriting_pairs_count()
    );

    context.set_result(|| GameMtlInfoReport::new(&file))?;

    Ok(())
  }
}
