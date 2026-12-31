use std::path::PathBuf;

use clap::{ArgMatches, Command};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_fs::read_file;
use xrf_gltf::GltfFile;
use xrf_output::OutputOptions;

use crate::info::report::ModelInfoReport;

/// Prints what is in a glTF model as text that stays the same until the model changes.
#[derive(Default)]
pub(crate) struct InfoCommand;

impl GenericCommand for InfoCommand {
  fn operation(&self) -> &'static str {
    "info"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to a glTF file (.glb or .gltf)")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[CommandExample {
      about: "Print the parts, materials, bones, hit shapes and clips of a model",
      line: "xrf-cli model info ./models/models/dynamics/weapons/wpn_ak74/wpn_ak74.glb",
    }]
  }

  fn declare(&self, command: Command) -> Command {
    command.about("Print the contents of a glTF model, as text that Git can compare")
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);
    let output: OutputOptions = context.get_output().clone();
    let file: GltfFile = GltfFile::read(&read_file(path, "Model was not read")?, |it| {
      read_file(&path.with_file_name(it), "A file that the model names was not read")
    })?;
    let report: ModelInfoReport = ModelInfoReport::read(&file)?;

    // The path is left out, as Git gives each version of a model one of its own.
    for line in report.format_lines() {
      xrf_output::info!(output, "{line}");
    }

    context.set_result(|| &report)?;

    Ok(())
  }
}
