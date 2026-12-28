use std::path::PathBuf;

use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use super::description::CliDescription;
use super::report::DocsDescribeReport;
use crate::command_registry::CommandRegistry;

#[derive(Default)]
pub(crate) struct DescribeCommand;

impl GenericCommand for DescribeCommand {
  fn operation(&self) -> &'static str {
    "describe"
  }

  fn input(&self) -> CommandInput {
    CommandInput::None
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about("Describe every CLI command as JSON, for the documentation site")
      .arg(
        Arg::new("dest")
          .help("File to write the description to")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = matches
      .get_one::<PathBuf>("dest")
      .expect("Expected valid output file to be provided");
    let output: OutputOptions = context.get_output().clone();

    let description: CliDescription = CliDescription::new(&CommandRegistry::list_all());
    let commands: usize = description.groups.iter().map(|group| group.commands.len()).sum();

    xrf_fs::write(path, description.to_json()?)?;

    xrf_output::success!(output, "Described {commands} commands in {}", format_path(path));

    context.set_result(|| DocsDescribeReport::new(path, commands))
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_cli_core::command::CommandResult;
  use xrf_cli_core::command::command_testing::run_command;
  use xrf_testing::GeneratedResources;

  use super::DescribeCommand;

  #[test]
  fn writes_the_description_to_its_file() -> CommandResult {
    let path: PathBuf = GeneratedResources::create_dir("docs_describe")?.join("cli.json");

    run_command(
      &DescribeCommand,
      &[
        String::from("describe"),
        String::from("--dest"),
        path.display().to_string(),
        String::from("--silent"),
      ],
    )?;

    assert!(xrf_fs::read_to_string(&path)?.starts_with("{\n  \"categories\": ["));

    Ok(())
  }
}
