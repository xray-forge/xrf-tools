use std::fmt::Write;

use serde_json::Value;
use xrf_game_wire::{
  GameAvailability, GameScriptDescription, GameScriptFunctionDescription, GameScriptFunctionKind,
  GameScriptParameterDescription, GameScriptSubject,
};

use crate::docs::game_docs_schema::GameDocsSchema;
use crate::docs::game_docs_text::GameDocsText;

/// Page of the functions that scripts and definitions call by name.
pub(crate) struct GameScriptPage;

impl GameScriptPage {
  pub(crate) fn write(script: &GameScriptDescription) -> String {
    let mut page: String = format!(
      "# Script functions\n\nNative functions that scripts and definitions call by name, version `{}` of the API. Each \
       runs in the game's tick, so what it changes is saved and replayed.\n",
      script.api_version
    );

    for function in &script.simulation.functions {
      page.push_str(&Self::write_function(function));
    }

    page
  }

  fn write_function(function: &GameScriptFunctionDescription) -> String {
    let GameScriptFunctionDescription {
      name,
      kind,
      subject,
      about,
      parameters,
      result,
    } = function;
    let kind: String = match (kind, result) {
      (GameScriptFunctionKind::Condition, _) => String::from("Condition"),
      (GameScriptFunctionKind::Value, Some(result)) => format!("Value ({})", Self::describe_value(result)),
      (GameScriptFunctionKind::Value, None) => String::from("Value"),
      (GameScriptFunctionKind::Action, _) => String::from("Action"),
    };
    let subject: &str = match subject {
      GameScriptSubject::None => "on the world",
      GameScriptSubject::Entity => "on an object, its first argument",
    };
    let mut text: String = format!(
      "\n## `{name}`\n\n{}\n\n{kind} {subject}.\n",
      GameDocsText::format_about(about, GameAvailability::Release)
    );

    if !parameters.is_empty() {
      text.push_str(
        "\n| Parameter | Required | Default | Takes | Description |\n| --------- | -------- | ------- | ----- | \
         ----------- |\n",
      );
    }

    for GameScriptParameterDescription {
      name,
      about,
      schema,
      unit,
      default,
      is_required,
    } in parameters
    {
      let mut takes: String = Self::describe_value(schema);

      if let Some(unit) = unit {
        takes = format!("{takes}, in {unit}");
      }

      // Writing to a `String` never fails.
      let _ = writeln!(
        text,
        "| `{name}` | {} | {} | {takes} | {} |",
        GameDocsText::format_required(*is_required),
        default.as_ref().map(|value| format!("`{value}`")).unwrap_or_default(),
        GameDocsText::format_cell(about, &[])
      );
    }

    text
  }

  /// Describes the values of `schema`, whose own description says more of a text than its type does, such as the kind
  /// of definition it names.
  fn describe_value(schema: &Value) -> String {
    match schema.get("description").and_then(Value::as_str) {
      Some(description) => String::from(description),
      None => GameDocsSchema::describe(schema),
    }
  }
}
