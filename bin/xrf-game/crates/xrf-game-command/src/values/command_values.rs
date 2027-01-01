use serde_json::{Map, Value};

use crate::command_signature::CommandSignature;
use crate::values::command_argument_error::CommandArgumentError;

/// Values of a command: a JSON object of its arguments by name, each checked against the signature.
///
/// A keyword and a repeated argument are always present; an optional argument left out is absent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandValues {
  pub(super) values: Map<String, Value>,
}

impl CommandValues {
  /// Reads the values from `given`, a JSON object of arguments by name; a null counts as left out.
  ///
  /// # Errors
  ///
  /// Refuses anything but an object, an unknown name, a missing required argument, and a value of another kind or past
  /// its bounds.
  pub fn read_json(signature: &CommandSignature, given: &Value) -> Result<Self, CommandArgumentError> {
    let given: &Map<String, Value> = given.as_object().ok_or_else(|| CommandArgumentError::NotObject {
      command: signature.format_name(),
    })?;
    let unknown: Option<&String> = given.keys().find(|name| {
      !signature
        .arguments
        .iter()
        .any(|argument| argument.name == name.as_str())
    });

    if let Some(name) = unknown {
      return Err(CommandArgumentError::Unknown {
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

  /// Returns argument `name`'s value, or `None` when it was left out or the command has no such argument.
  pub fn get(&self, name: &str) -> Option<&Value> {
    self.values.get(name)
  }

  /// Returns the values as a JSON object.
  pub fn to_value(&self) -> Value {
    Value::Object(self.values.clone())
  }
}
