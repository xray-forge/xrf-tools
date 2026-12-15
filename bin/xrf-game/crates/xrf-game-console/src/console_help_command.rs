use xrf_game_command::{CommandAvailability, CommandDeclaration};

use crate::console_help_arguments::ConsoleHelpArguments;

/// `help [name]`, the console's own: lists every command, a group once with its verbs; with a name, what the group,
/// the command or the variable it names takes. The registry runs it, since it reads the registry, unless a command
/// registered under its name takes its place.
pub struct ConsoleHelpCommand;

impl CommandDeclaration for ConsoleHelpCommand {
  const NAME: &'static str = "help";
  const ABOUT: &'static str = "the commands; with a command's or a variable's name, what it takes";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = ConsoleHelpArguments;
}
