use serde_json::{Value, json};

use crate::answer::command_answer_kind::CommandAnswerKind;

/// Field of a command's typed answer, as `CommandAnswer::describe` lists it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandAnswerField {
  /// Name in JSON, as the field is written.
  pub name: &'static str,
  /// Description, from the field's doc.
  pub help: &'static str,
  pub kind: CommandAnswerKind,
  /// Whether the value may be null, for an `Option`; the field is written either way.
  pub is_optional: bool,
}

impl CommandAnswerField {
  /// Creates the field's property in the answer's schema: its type keys and description.
  pub fn create_schema(&self) -> Value {
    let mut schema: Value = self.kind.create_schema(self.is_optional);

    schema["description"] = json!(self.help);

    schema
  }
}
