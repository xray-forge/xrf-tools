use serde_json::{Map, Value};

use crate::command::command_signature::CommandSignature;
use crate::command::values::command_refusal::CommandRefusal;

/// A command's values: a JSON object of its arguments by name, each checked against its signature and held as its kind
/// holds it, a keyword and a repeated argument always present and an optional one absent where not given. Read from a
/// console line's words or from JSON (MCP, a script's table), written back to words for built lines, and read into the
/// command's arguments' type through serde.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandValues {
  pub(super) values: Map<String, Value>,
}

impl CommandValues {
  /// Values read from `given`, a JSON object of arguments by name, checked against `signature`; a null is a value
  /// left out.
  ///
  /// # Errors
  ///
  /// Refuses anything but an object, a name `signature` has no argument by, a required argument left out, and a value
  /// of another kind or past its bounds.
  pub fn read_json(signature: &CommandSignature, given: &Value) -> Result<Self, CommandRefusal> {
    let given: &Map<String, Value> = given.as_object().ok_or_else(|| CommandRefusal::NotObject {
      command: signature.format_name(),
    })?;
    let unknown: Option<&String> = given.keys().find(|name| {
      !signature
        .arguments
        .iter()
        .any(|argument| argument.name == name.as_str())
    });

    if let Some(name) = unknown {
      return Err(CommandRefusal::Unknown {
        command: signature.format_name(),
        name: name.clone(),
        names: signature.arguments.iter().map(|argument| argument.name).collect(),
      });
    }

    let mut values: Map<String, Value> = Map::new();

    for argument in &signature.arguments {
      let value: Option<Value> = match given.get(argument.name).filter(|value| !value.is_null()) {
        Some(value) => Some(argument.check_json(value)?),
        None => argument.read_absent(signature)?,
      };

      if let Some(value) = value {
        values.insert(String::from(argument.name), value);
      }
    }

    Ok(Self { values })
  }

  /// Argument `name`'s value; none where it was left out or the command has no such argument.
  pub fn get(&self, name: &str) -> Option<&Value> {
    self.values.get(name)
  }

  /// The values as the JSON object they are.
  pub fn to_value(&self) -> Value {
    Value::Object(self.values.clone())
  }
}
