use xrf_game_command::CommandDeclaration;

use crate::console_family::ConsoleFamily;
use crate::console_reply::ConsoleReply;

/// A command the console runs from its declaration: what it does with the arguments a line or values read into.
/// `ConsoleCommand::of` makes the registry's command of it, its name, usage, help and listed arguments read from its
/// signature, so its help, its completion, its refusals and the lines others build of it share one source.
pub trait ConsoleDeclaration<F: ConsoleFamily>: CommandDeclaration {
  /// Runs it against `context` with `arguments`, read from a line's words or from values and held to its signature.
  fn run(context: &mut F::Context<'_>, arguments: Self::Arguments) -> ConsoleReply;
}
