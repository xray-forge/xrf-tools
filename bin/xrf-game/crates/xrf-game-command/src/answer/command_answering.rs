use crate::answer::command_answer::CommandAnswer;
use crate::command_declaration::CommandDeclaration;

/// Command that gives a typed answer beside its lines, as its exposed tool's structured content.
pub trait CommandAnswering: CommandDeclaration {
  /// Type of the answer.
  type Answer: CommandAnswer;
}
