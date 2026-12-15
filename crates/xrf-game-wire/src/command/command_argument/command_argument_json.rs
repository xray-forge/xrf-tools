use serde_json::{Map, Value, json};

use crate::command::command_argument::command_argument::CommandArgument;
use crate::command::command_kind::CommandKind;
use crate::command::command_presence::CommandPresence;
use crate::command::values::command_refusal::CommandRefusal;

/// An argument's value read from JSON, as MCP and a script send it, and its JSON schema.
impl CommandArgument {
  /// `value` checked against its kind and bounds and held as its kind holds it (a real as a fraction, a whole as an
  /// integer); a repeated argument's a list of such values.
  ///
  /// # Errors
  ///
  /// Refuses a value of another kind or past its bounds.
  pub(crate) fn check_json(&self, value: &Value) -> Result<Value, CommandRefusal> {
    if self.presence != CommandPresence::Repeated {
      return self.check_json_item(value);
    }

    let items: &Vec<Value> = value
      .as_array()
      .ok_or_else(|| self.refuse_kind("a list", Self::format_given(value)))?;

    items
      .iter()
      .map(|item| self.check_json_item(item))
      .collect::<Result<Vec<Value>, CommandRefusal>>()
      .map(Value::Array)
  }

  /// Its property in a command's JSON schema, as the bridge writes its tools' (`type`, bounds, `description`).
  pub fn create_schema(&self) -> Value {
    let mut schema: Map<String, Value> = match self.presence {
      CommandPresence::Repeated => Map::from_iter([
        (String::from("type"), Value::from("array")),
        (String::from("items"), Self::create_kind_schema(&self.kind)),
      ]),
      _ => match Self::create_kind_schema(&self.kind) {
        Value::Object(schema) => schema,
        _ => Map::new(),
      },
    };

    schema.insert(String::from("description"), Value::from(self.help));

    Value::Object(schema)
  }

  /// One value of `kind` in a schema.
  fn create_kind_schema(kind: &CommandKind) -> Value {
    match kind {
      CommandKind::Switch | CommandKind::Flag => json!({ "type": "boolean" }),
      CommandKind::Choice { values } => json!({ "type": "string", "enum": values }),
      CommandKind::Whole { min, max } => json!({ "type": "integer", "minimum": min, "maximum": max }),
      CommandKind::Real { min, max } => json!({ "type": "number", "minimum": min, "maximum": max }),
      CommandKind::Text { most } | CommandKind::Supplied { most, .. } => {
        json!({ "type": "string", "minLength": 1, "maxLength": most })
      }
      CommandKind::Rest { most } => json!({ "type": "string", "maxLength": most }),
      CommandKind::Point { min, max } => json!({
        "type": "array",
        "items": { "type": "number", "minimum": min, "maximum": max },
        "minItems": 3,
        "maxItems": 3
      }),
    }
  }

  /// One value checked against its kind.
  fn check_json_item(&self, value: &Value) -> Result<Value, CommandRefusal> {
    let refuse = |expected: &'static str| self.refuse_kind(expected, Self::format_given(value));

    match &self.kind {
      CommandKind::Switch | CommandKind::Flag => {
        value.as_bool().map(Value::Bool).ok_or_else(|| refuse("true or false"))
      }
      CommandKind::Choice { values } => self.check_choice(value.as_str().ok_or_else(|| refuse("a word"))?, values),
      CommandKind::Whole { min, max } => {
        let whole: i64 = match (value.as_i64(), value.as_f64()) {
          (Some(whole), _) => whole,
          // A fraction with nothing past its point, as a script's numbers are, within what a whole number holds.
          (None, Some(number)) if number.fract() == 0.0 && number.abs() < 2f64.powi(63) => number as i64,
          _ => return Err(refuse("a whole number")),
        };

        self.check_whole(whole, *min, *max)
      }
      CommandKind::Real { min, max } => self.check_real(value.as_f64().ok_or_else(|| refuse("a number"))?, *min, *max),
      CommandKind::Text { most } | CommandKind::Supplied { most, .. } => {
        self.check_text(value.as_str().ok_or_else(|| refuse("one word"))?, *most, true)
      }
      CommandKind::Rest { most } => self.check_text(value.as_str().ok_or_else(|| refuse("text"))?, *most, false),
      CommandKind::Point { min, max } => {
        let point: &Vec<Value> = value
          .as_array()
          .filter(|point| point.len() == 3)
          .ok_or_else(|| refuse("three numbers, x y z"))?;

        point
          .iter()
          .map(|axis| self.check_real(axis.as_f64().ok_or_else(|| refuse("three numbers, x y z"))?, *min, *max))
          .collect::<Result<Vec<Value>, CommandRefusal>>()
          .map(Value::Array)
      }
    }
  }

  /// A given JSON value as a refusal names it: a string as written, anything else as its JSON.
  fn format_given(value: &Value) -> String {
    match value {
      Value::String(text) => text.clone(),
      _ => value.to_string(),
    }
  }
}
