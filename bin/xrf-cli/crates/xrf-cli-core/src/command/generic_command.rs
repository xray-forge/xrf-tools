use clap::{ArgMatches, Command};

use crate::command::{CommandContext, CommandExample, CommandInput, CommandResult};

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

  /// Returns the command lines its help and reference show; none by default.
  fn list_examples(&self) -> &'static [CommandExample] {
    &[]
  }

  /// Builds the clap command, named after the operation.
  fn init(&self) -> Command {
    let command: Command = self.declare(self.input().declare(Command::new(self.operation())));
    let examples: &[CommandExample] = self.list_examples();

    if examples.is_empty() {
      command
    } else {
      command.after_help(CommandExample::format_help(examples))
    }
  }

  /// Runs the command.
  ///
  /// It reads its own arguments, prints through `context.get_output()` and deposits a structured result with
  /// [`CommandContext::set_result`]. The reporting flags, the envelope and the exit code are the caller's.
  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult;
}
