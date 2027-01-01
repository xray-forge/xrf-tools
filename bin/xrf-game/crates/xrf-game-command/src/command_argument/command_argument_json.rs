use serde_json::{Map, Value, json};

use crate::command_argument::command_argument::CommandArgument;
use crate::command_kind::CommandKind;
use crate::command_presence::CommandPresence;
use crate::command_real_bounds::CommandRealBounds;
use crate::command_real_end::CommandRealEnd;
use crate::values::command_argument_error::CommandArgumentError;

/// JSON values of an argument, as MCP and scripts send them, and its JSON schema.
impl CommandArgument {
  /// Checks `value` against the kind and bounds and returns it as the kind holds it: a real as a fraction, a whole as
  /// an integer.
  ///
  /// A repeated argument takes a list of such values.
  ///
  /// # Errors
  ///
  /// Refuses a value of another kind or past its bounds.
  pub(crate) fn check_json(&self, value: &Value) -> Result<Value, CommandArgumentError> {
    if self.presence != CommandPresence::Repeated {
      return self.check_json_item(value);
    }

    let items: &Vec<Value> = value
      .as_array()
      .ok_or_else(|| self.refuse_kind("a list", Self::format_given(value)))?;

    items
      .iter()
      .map(|item| self.check_json_item(item))
      .collect::<Result<Vec<Value>, CommandArgumentError>>()
      .map(Value::Array)
  }

  /// Creates the argument's property in the command's JSON schema (`type`, bounds, `description`).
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

  /// Creates the schema of one value of `kind`.
  fn create_kind_schema(kind: &CommandKind) -> Value {
    match kind {
      CommandKind::Switch | CommandKind::Flag => json!({ "type": "boolean" }),
      CommandKind::Choice { values } => json!({ "type": "string", "enum": values }),
      CommandKind::Whole { min, max } => json!({ "type": "integer", "minimum": min, "maximum": max }),
      CommandKind::Real(bounds) => Self::create_real_schema(bounds),
      CommandKind::Text { most } | CommandKind::Supplied { most, .. } => {
        json!({ "type": "string", "minLength": 1, "maxLength": most })
      }
      CommandKind::Rest { most } => json!({ "type": "string", "maxLength": most }),
      CommandKind::Point(bounds) => json!({
        "type": "array",
        "items": Self::create_real_schema(bounds),
        "minItems": 3,
        "maxItems": 3
      }),
    }
  }

  /// Creates the schema of a real number within `bounds`, with an open end as an exclusive bound and no key for an
  /// undeclared one.
  fn create_real_schema(bounds: &CommandRealBounds) -> Value {
    let mut schema: Map<String, Value> = Map::from_iter([(String::from("type"), Value::from("number"))]);

    Self::insert_real_end(&mut schema, bounds.min, "minimum", "exclusiveMinimum");
    Self::insert_real_end(&mut schema, bounds.max, "maximum", "exclusiveMaximum");

    Value::Object(schema)
  }

  /// Writes a declared `end` to `schema` under the key `closed` or `open`.
  fn insert_real_end(schema: &mut Map<String, Value>, end: CommandRealEnd, closed: &str, open: &str) {
    match end {
      CommandRealEnd::Closed(value) => {
        schema.insert(String::from(closed), Value::from(value));
      }
      CommandRealEnd::Open(value) => {
        schema.insert(String::from(open), Value::from(value));
      }
      CommandRealEnd::Undeclared => {}
    }
  }

  /// Checks one value against the kind.
  fn check_json_item(&self, value: &Value) -> Result<Value, CommandArgumentError> {
    let refuse = |expected: &'static str| self.refuse_kind(expected, Self::format_given(value));

    match &self.kind {
      CommandKind::Switch | CommandKind::Flag => {
        value.as_bool().map(Value::Bool).ok_or_else(|| refuse("true or false"))
      }
      CommandKind::Choice { values } => {
        self.check_choice(value.as_str().ok_or_else(|| refuse("a word"))?, values, false)
      }
      CommandKind::Whole { min, max } => {
        let whole: i64 = match (value.as_i64(), value.as_f64()) {
          (Some(whole), _) => whole,
          // A script may send a whole number as a fraction with nothing after its point.
          (None, Some(number)) if number.fract() == 0.0 && number.abs() < 2f64.powi(63) => number as i64,
          (None, Some(number)) if number.fract() == 0.0 => {
            return Err(self.refuse_whole_bounds(Self::format_given(value), *min, *max));
          }
          _ => return Err(refuse("a whole number")),
        };

        self.check_whole(whole, *min, *max)
      }
      CommandKind::Real(bounds) => {
        let number: f64 = value.as_f64().ok_or_else(|| refuse("a number"))?;

        self.check_real(number, bounds, CommandRealBounds::format_given(number))
      }
      CommandKind::Text { most } | CommandKind::Supplied { most, .. } => {
        self.check_text(value.as_str().ok_or_else(|| refuse("one word"))?, *most, true)
      }
      CommandKind::Rest { most } => self.check_text(value.as_str().ok_or_else(|| refuse("text"))?, *most, false),
      CommandKind::Point(bounds) => {
        let point: &Vec<Value> = value
          .as_array()
          .filter(|point| point.len() == 3)
          .ok_or_else(|| refuse("three numbers, x y z"))?;

        point
          .iter()
          .map(|axis| {
            let number: f64 = axis.as_f64().ok_or_else(|| refuse("three numbers, x y z"))?;

            self.check_real(number, bounds, CommandRealBounds::format_given(number))
          })
          .collect::<Result<Vec<Value>, CommandArgumentError>>()
          .map(Value::Array)
      }
    }
  }

  /// Formats a JSON value for a refusal: a string without quotes, anything else as JSON.
  fn format_given(value: &Value) -> String {
    match value {
      Value::String(text) => text.clone(),
      _ => value.to_string(),
    }
  }
}
