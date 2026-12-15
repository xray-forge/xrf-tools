use serde_json::{Value, json};

use crate::command::answer::command_answer_kind::CommandAnswerKind;

/// One field of a command's typed answer, as its type describes it (`CommandAnswer::describe`): its name as written,
/// its doc as its description, its JSON type, and whether it may be null.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandAnswerField {
  /// The name it is written by, its field's.
  pub name: &'static str,
  /// What it holds, its field's doc.
  pub help: &'static str,
  pub kind: CommandAnswerKind,
  /// Whether it may be null, as an `Option` is; it is written either way.
  pub is_optional: bool,
}

impl CommandAnswerField {
  /// Its property in its answer's schema: its kind's type keys and its description.
  pub fn create_schema(&self) -> Value {
    let mut schema: Value = self.kind.create_schema(self.is_optional);

    schema["description"] = json!(self.help);

    schema
  }
}
