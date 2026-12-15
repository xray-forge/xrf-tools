use crate::command::answer::command_answer::CommandAnswer;
use crate::command::command_declaration::CommandDeclaration;

/// A command that answers a typed value beside its lines, as its exposed tool's structured content: declared beside
/// its `CommandDeclaration`, so a command with no answer type answers lines alone and states nothing.
pub trait CommandAnswering: CommandDeclaration {
  /// The type it answers.
  type Answer: CommandAnswer;
}
