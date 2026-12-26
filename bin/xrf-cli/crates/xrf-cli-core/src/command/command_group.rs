use clap::Command;

use crate::command::GenericCommand;

/// Domain of related commands, registered in the CLI and in the generated reference.
///
/// Each domain declares its group in its crate's `<domain>_group.rs`.
pub struct CommandGroup {
  /// Lowercase name of the domain on the command line.
  pub slug: &'static str,
  /// Display name of the domain, with acronyms in capitals.
  pub label: &'static str,
  /// Description in the root help.
  pub about: &'static str,
  pub commands: Vec<Box<dyn GenericCommand>>,
}

impl CommandGroup {
  /// Builds the domain's clap command with its operations.
  pub fn init(&self) -> Command {
    self.commands.iter().fold(
      Command::new(self.slug).about(self.about).arg_required_else_help(true),
      |group, command| group.subcommand(command.init()),
    )
  }
}
