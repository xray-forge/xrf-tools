use clap::{ArgMatches, Command};

use crate::command::{CommandContext, CommandInput, CommandResult};

/// Operation of the CLI.
pub trait GenericCommand: Sync {
  /// Creates the boxed command its domain group registers.
  fn new_box() -> Box<Self>
  where
    Self: Sized + Default,
  {
    Box::new(Self::default())
  }

  /// Name of the operation within its domain.
  fn operation(&self) -> &'static str;

  /// Returns the command's positional input, declared before [`Self::declare`] adds the rest.
  ///
  /// A command that reads no path returns [`CommandInput::None`].
  fn input(&self) -> CommandInput;

  /// Declares the command's about text and named arguments on `command`, which already has its name and input.
  fn declare(&self, command: Command) -> Command;

  /// Builds the clap command, named after the operation.
  fn init(&self) -> Command {
    self.declare(self.input().declare(Command::new(self.operation())))
  }

  /// Runs the command.
  ///
  /// It reads its own arguments, prints through `context.get_output()` and deposits a structured result with
  /// [`CommandContext::set_result`]. The reporting flags, the envelope and the exit code are the caller's.
  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult;
}
