use serde_json::{Value, json};

/// JSON type of an answer's field, from its Rust type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandAnswerKind {
  /// `bool`: true or false.
  Switch,
  /// Whole number type: an integer, never negative unless `is_signed`.
  Whole { is_signed: bool },
  /// `f32` or `f64`: a number.
  Real,
  /// `String`: a string.
  Text,
  /// `[f32; 3]` or `[f64; 3]`: three numbers, x y z.
  Point,
}

impl CommandAnswerKind {
  /// Creates the JSON schema's type keys, with null among the types when `is_optional` (`["integer", "null"]`).
  pub fn create_schema(self, is_optional: bool) -> Value {
    let name: &str = match self {
      Self::Switch => "boolean",
      Self::Whole { .. } => "integer",
      Self::Real => "number",
      Self::Text => "string",
      Self::Point => "array",
    };
    let mut schema: Value = json!({ "type": if is_optional { json!([name, "null"]) } else { json!(name) } });

    match self {
      Self::Whole { is_signed: false } => schema["minimum"] = json!(0),
      Self::Point => {
        schema["items"] = json!({ "type": "number" });
        schema["minItems"] = json!(3);
        schema["maxItems"] = json!(3);
      }
      _ => {}
    }

    schema
  }
}
