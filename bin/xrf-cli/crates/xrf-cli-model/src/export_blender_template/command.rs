use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfError;
use xrf_fs::{StagedFile, WrittenFiles, format_path};
use xrf_output::OutputOptions;

use crate::export_blender_template::blender_template::BlenderTemplate;

/// Writes the application template that sets Blender up for the models.
#[derive(Default)]
pub(crate) struct ExportBlenderTemplateCommand;

impl GenericCommand for ExportBlenderTemplateCommand {
  fn operation(&self) -> &'static str {
    "export-blender-template"
  }

  fn input(&self) -> CommandInput {
    CommandInput::None
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[CommandExample {
      about: "Write the template to install in Blender",
      line: "xrf-cli model export-blender-template --dest ./xrf-blender-template.zip",
    }]
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about(
        "Write the template that sets Blender up for glTF models: the frame rate of clips, and textures as references",
      )
      .arg(
        Arg::new("dest")
          .help("Archive (.zip) to write, for Install Application Template in Blender's menu")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("force")
          .help("Replace a file that is already at the destination")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("the destination is required");
    let output: OutputOptions = context.get_output().clone();

    WrittenFiles::of_path(destination).ensure_free(matches.get_flag("force"))?;
    StagedFile::write_creating_directories(destination, &BlenderTemplate::render()?)
      .map_err(|error| XrfError::io(format!("The template was not written: {error}"), error.kind()))?;

    xrf_output::info!(output, "Wrote the template into {}", format_path(destination));
    xrf_output::info!(
      output,
      "In Blender, choose Install Application Template in the menu of the Blender icon, then File > New > XRF before \
       each import"
    );

    Ok(())
  }
}
