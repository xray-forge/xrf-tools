use std::fmt::Write;

use xrf_game_wire::{
  GameAvailability, GameFieldDescription, GameFieldShape, GameScriptDescription, GameScriptEventDescription,
  GameScriptFunctionDescription, GameScriptFunctionKind, GameScriptSubject, GameValueDescription,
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

    page.push_str(&Self::write_events(&script.simulation.events));

    page
  }

  fn write_events(events: &[GameScriptEventDescription]) -> String {
    let mut text: String = String::from(
      "\n## Events\n\nEvents that the game itself tells. A rule or a transition waits for one by its name, as in \
       `when.event = death`, and names its entities by their roles. A definition of the kind \
       [event](definitions/event.md) declares more.\n\n| Event | Roles | Description |\n| ----- | ----- | \
       ----------- |\n",
    );

    for GameScriptEventDescription { name, about, roles } in events {
      let roles: Vec<String> = roles.iter().map(|role| format!("`{role}`")).collect();

      // Writing to a `String` never fails.
      let _ = writeln!(
        text,
        "| `{name}` | {} | {} |",
        roles.join(", "),
        GameDocsText::format_cell(about, &[])
      );
    }

    text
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
      GameScriptSubject::OptionalEntity => "on the world, or on an object given as its first argument",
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

    for GameFieldDescription {
      name,
      about,
      shape,
      default,
      is_required,
    } in parameters
    {
      let takes: String = shape.get_value().map(Self::describe_value).unwrap_or_default();
      let several: &str = match shape {
        GameFieldShape::List { .. } => "list of: ",
        GameFieldShape::NamedValues { .. } => "under names: ",
        _ => "",
      };

      // Writing to a `String` never fails.
      let _ = writeln!(
        text,
        "| `{name}` | {} | {} | {several}{takes} | {} |",
        GameDocsText::format_required(*is_required),
        default.as_ref().map(|value| format!("`{value}`")).unwrap_or_default(),
        GameDocsText::format_cell(about, &[])
      );
    }

    text
  }

  /// Describes the values that `value` takes, with a link to the kind it names.
  fn describe_value(value: &GameValueDescription) -> String {
    let text: String = match &value.reference {
      Some(kind) => format!("name of [{kind}](definitions/{kind}.md)"),
      None => GameDocsSchema::describe(&value.schema),
    };

    match &value.unit {
      Some(unit) => format!("{text}, in {unit}"),
      None => text,
    }
  }
}
