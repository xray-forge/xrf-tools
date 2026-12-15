use serde_json::Value;

use crate::command::answer::command_answer::CommandAnswer;
use crate::command::answer::command_answering::CommandAnswering;
use crate::command::command_declaration::CommandDeclaration;
use crate::command::command_signature::CommandSignature;
use crate::command::values::command_refusal::CommandRefusal;
use crate::command::values::command_values::CommandValues;

/// A command the bridge offers agents as a tool of its own, as the catalog lists it (`GameExposedCommands`): the
/// tool's name, the command's declared signature, which the tool's schema and description are written from and a
/// call's arguments are checked against, by the bridge before it sends them and by the game as it takes them, and the
/// schema of the typed answer it gives beside its lines, its tool's output schema, where it declares one.
#[derive(Clone, Copy, Debug)]
pub struct GameExposedCommand {
  /// The tool's name, `game_` and a word for what it does (`game_pose`).
  pub tool: &'static str,
  /// The declaration's signature (`CommandDeclaration::signature`).
  signature: fn() -> CommandSignature,
  /// Its answer's schema (`CommandAnswer::create_schema`); none for a command answering lines alone.
  answer: Option<fn() -> Value>,
}

impl GameExposedCommand {
  /// Command `C` offered as tool `tool`.
  ///
  /// # Panics
  ///
  /// Where `C` is not declared exposed (`CommandDeclaration::IS_EXPOSED`): in the catalog's constant, as it compiles.
  pub const fn of<C: CommandDeclaration>(tool: &'static str) -> Self {
    assert!(C::IS_EXPOSED, "a command the catalog lists is declared exposed");

    Self {
      tool,
      signature: C::signature,
      answer: None,
    }
  }

  /// Command `C` offered as tool `tool`, answering its typed answer (`CommandAnswering::Answer`) beside its lines.
  ///
  /// # Panics
  ///
  /// Where `C` is not declared exposed, as [`Self::of`].
  pub const fn answering<C: CommandAnswering>(tool: &'static str) -> Self {
    let command: Self = Self::of::<C>(tool);

    Self {
      answer: Some(<C::Answer as CommandAnswer>::create_schema),
      ..command
    }
  }

  /// The command's signature, as its declaration gives it.
  pub fn signature(&self) -> CommandSignature {
    (self.signature)()
  }

  /// The schema of its typed answer, its tool's output schema; none for a command answering lines alone.
  pub fn create_answer_schema(&self) -> Option<Value> {
    self.answer.map(|create| create())
  }

  /// `given`, a call's arguments by name, as the command's values, checked against its signature.
  ///
  /// # Errors
  ///
  /// Refuses what `CommandValues::read_json` refuses: anything but an object, a name the command takes no argument by,
  /// a required argument left out, and a value of another kind or past its bounds.
  pub fn read_values(&self, given: &Value) -> Result<CommandValues, CommandRefusal> {
    CommandValues::read_json(&self.signature(), given)
  }
}
