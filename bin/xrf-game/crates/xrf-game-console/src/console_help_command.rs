use xrf_game_command::{CommandDeclaration, Release};

use crate::console_help_arguments::ConsoleHelpArguments;

/// Built-in `help [name]`: lists every command, or describes the named group, command or variable.
///
/// The registry runs it, because it reads the registry, unless a command registered under its name overrides it.
pub struct ConsoleHelpCommand;

impl CommandDeclaration for ConsoleHelpCommand {
  const NAME: &'static str = "help";
  const ABOUT: &'static str = "lists the commands. With the name of a command or variable, describes it";

  type Availability = Release;
  type Arguments = ConsoleHelpArguments;
}
