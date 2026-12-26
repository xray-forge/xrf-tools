use xrf_game_command::CommandDeclaration;

use crate::console_family::ConsoleFamily;
use crate::console_reply::ConsoleReply;

/// Console command as a declaration with the code it runs, registered through `ConsoleCommand::of`.
pub trait ConsoleDeclaration<F: ConsoleFamily>: CommandDeclaration {
  /// Runs the command against `context` with `arguments` checked against its signature.
  fn run(context: &mut F::Context<'_>, arguments: Self::Arguments) -> ConsoleReply;
}
