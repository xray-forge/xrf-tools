use serde_json::Value;

use crate::docs::game_docs_text::GameDocsText;

/// Reader of the JSON Schemas in the game's description, which the pages write in words.
pub(crate) struct GameDocsSchema;

impl GameDocsSchema {
  /// Largest whole number a schema bounds only because JSON holds no larger one exactly; such a bound is left out.
  const LARGEST_EXACT: f64 = 9_007_199_254_740_991.0;

  /// Describes in words the values that `schema` takes: its alternatives, its choices, or its type with its bounds.
  pub(crate) fn describe(schema: &Value) -> String {
    if let Some(alternatives) = schema.get("anyOf").and_then(Value::as_array) {
      return alternatives
        .iter()
        .map(Self::describe)
        .collect::<Vec<String>>()
        .join(", or ");
    }

    if let Some(choices) = schema.get("enum").and_then(Value::as_array) {
      return GameDocsText::format_words(choices.iter().filter_map(Value::as_str));
    }

    match schema.get("type").and_then(Value::as_str) {
      Some("boolean") => String::from("true or false"),
      Some("integer") => format!("whole number{}", Self::describe_bounds(schema)),
      Some("number") => format!("number{}", Self::describe_bounds(schema)),
      Some("string") => String::from(match schema.get("format").and_then(Value::as_str) {
        Some("condition") => "condition",
        Some("entity") => "entity: actor, a role of the event waited for, such as subject, or a fact that holds one",
        _ => "text",
      }),
      Some("array") => Self::describe_list(schema),
      Some(other) => String::from(other),
      None => String::from("any value"),
    }
  }

  /// Describes the number of values and the values of the list `schema`.
  fn describe_list(schema: &Value) -> String {
    let count = |key: &str| -> Option<u64> { schema.get(key).and_then(Value::as_u64) };
    let length: String = match (count("minItems"), count("maxItems")) {
      (Some(least), Some(most)) if least == most => format!("{least} values"),
      (Some(least), Some(most)) => format!("{least} to {most} values"),
      (None, Some(most)) => format!("up to {most} values"),
      (_, None) => String::from("a list of values"),
    };

    match schema.get("items") {
      Some(items) => format!("{length}, each a {}", Self::describe(items)),
      None => length,
    }
  }

  /// Describes the bounds of the number `schema`, to follow its type: ` from 0 to 1`, or nothing without bounds.
  pub(crate) fn describe_bounds(schema: &Value) -> String {
    let bound = |key: &str| -> Option<f64> {
      schema
        .get(key)
        .and_then(Value::as_f64)
        .filter(|bound| bound.abs() < Self::LARGEST_EXACT)
    };
    let least: Option<String> = bound("minimum")
      .map(|least| format!(" from {least}"))
      .or_else(|| bound("exclusiveMinimum").map(|least| format!(" above {least}")));
    let most: Option<String> = bound("maximum")
      .map(|most| format!(" to {most}"))
      .or_else(|| bound("exclusiveMaximum").map(|most| format!(" below {most}")));

    match (least, most) {
      (None, Some(most)) if most.starts_with(" to") => format!(" up{most}"),
      (least, most) => [least, most].into_iter().flatten().collect(),
    }
  }
}
