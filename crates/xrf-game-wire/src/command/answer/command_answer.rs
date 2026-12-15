use serde::Serialize;
use serde_json::{Map, Value};

use crate::command::answer::command_answer_field::CommandAnswerField;

/// A command's typed answer, given beside its lines to a caller that reads values rather than text, as an agent's
/// tool's structured content: its fields described by its type (`#[derive(CommandAnswer)]`), so the schema its tool
/// lists as its output is written from the type the command answers, as its input schema is from its arguments.
pub trait CommandAnswer: Serialize {
  /// Its fields in order.
  fn describe() -> Vec<CommandAnswerField>;

  /// Its schema, the bridge's style: an object of its fields by name, each written, null for an optional one left
  /// empty, so every field is required, and no other names.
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
