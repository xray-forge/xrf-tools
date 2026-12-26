use serde::Serialize;
use serde_json::{Map, Value};

use crate::answer::command_answer_field::CommandAnswerField;

/// Typed answer a command gives beside its lines, for callers that read values, such as an agent's tool.
///
/// `#[derive(CommandAnswer)]` describes its fields, from which the tool's output schema is written.
pub trait CommandAnswer: Serialize {
  /// Lists the answer's fields in order.
  fn describe() -> Vec<CommandAnswerField>;

  /// Creates the answer's JSON schema: an object with every field required, null for an empty optional one, and no
  /// other names.
  fn create_schema() -> Value {
    let fields: Vec<CommandAnswerField> = Self::describe();
    let properties: Map<String, Value> = fields
      .iter()
      .map(|field| (String::from(field.name), field.create_schema()))
      .collect();
    let required: Vec<Value> = fields.iter().map(|field| Value::from(field.name)).collect();

    Value::Object(Map::from_iter([
      (String::from("type"), Value::from("object")),
      (String::from("properties"), Value::Object(properties)),
      (String::from("required"), Value::Array(required)),
      (String::from("additionalProperties"), Value::Bool(false)),
    ]))
  }
}
