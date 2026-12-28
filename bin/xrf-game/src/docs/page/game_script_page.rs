use std::fmt::Write;

use xrf_game_wire::{
  GameAvailability, GameFieldDescription, GameFieldShape, GameScriptDescription, GameScriptEventDescription,
  GameScriptFunctionDescription, GameScriptFunctionKind, GameScriptSubject, GameValueDescription,
};

use crate::docs::entry::game_docs_entry::GameDocsEntry;
use crate::docs::game_docs_schema::GameDocsSchema;
use crate::docs::game_docs_text::GameDocsText;

/// Page of the functions that scripts and definitions call by name.
pub(crate) struct GameScriptPage;

impl GameScriptPage {
  const EVENTS: &'static str = "
## Events

Events that the game itself tells. A rule or a transition waits for one by its name, as in `when.event = death`, and
names its entities by their roles. A definition of the kind [`event`](./definitions/event.md) declares more.
";

  pub(crate) fn write(script: &GameScriptDescription) -> String {
    let mut page: String = format!(
      "# Script functions\n\nNative functions that scripts and definitions call by name, version `{}` of the API. Each \
       runs in the game's tick, so what it changes is saved and replayed.\n\n## Functions\n",
      script.api_version
    );

    page.extend(script.simulation.functions.iter().map(Self::write_function));
    page.push_str(Self::EVENTS);
    page.extend(script.simulation.events.iter().map(Self::write_event));

    page
  }

  fn write_event(event: &GameScriptEventDescription) -> String {
    let GameScriptEventDescription { name, about, roles } = event;

    format!(
      "\n### `{name}` {{#event-{name}}}\n\n{}\n\nRoles: {}.\n",
      GameDocsText::format_about(about, GameAvailability::Release),
      GameDocsText::format_words(roles.iter().map(String::as_str))
    )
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
    let kind: &str = match kind {
      GameScriptFunctionKind::Condition => "Condition",
      GameScriptFunctionKind::Value => "Value",
      GameScriptFunctionKind::Action => "Action",
    };
    let subject: &str = match subject {
      GameScriptSubject::None => "on the world",
      GameScriptSubject::Entity => "on an object, its first argument",
      GameScriptSubject::OptionalEntity => "on the world, or on an object given as its first argument",
    };
    let mut text: String = format!("\n### `{name}` {{#{name}}}\n\n{kind} {subject}.",);

    if let Some(result) = result {
      // Writing to a `String` never fails.
      let _ = write!(text, " Returns: {}.", Self::describe_value(result));
    }

    // Writing to a `String` never fails.
    let _ = writeln!(
      text,
      "\n\n{}",
      GameDocsText::format_about(about, GameAvailability::Release)
    );

    text.extend(
      parameters
        .iter()
        .map(|parameter| Self::create_entry(parameter, name).write(4)),
    );

    text
  }

  fn create_entry(parameter: &GameFieldDescription, function: &str) -> GameDocsEntry {
    let several: &str = match parameter.shape {
      GameFieldShape::List { .. } => "list of: ",
      GameFieldShape::NamedValues { .. } => "under names: ",
      _ => "",
    };
    let value: Option<&GameValueDescription> = parameter.shape.get_value();

    GameDocsEntry {
      name: parameter.name.clone(),
      id: format!("{function}.{}", parameter.name),
      is_required: parameter.is_required,
      default: parameter.default.as_ref().map(|value| format!("`{value}`")),
      takes: value.map(|value| format!("{several}{}", Self::describe_value(value))),
      about: GameDocsText::format_about(&parameter.about, GameAvailability::Release),
      values: value
        .map(|value| GameDocsText::list_words(&value.words))
        .unwrap_or_default(),
      ..GameDocsEntry::default()
    }
  }

  /// Describes the values that `value` takes, with a link to the kind it names.
  fn describe_value(value: &GameValueDescription) -> String {
    let text: String = match &value.reference {
      Some(kind) => format!("name of [`{kind}`](./definitions/{kind}.md)"),
      None => GameDocsSchema::describe(&value.schema),
    };

    match &value.unit {
      Some(unit) => format!("{text}, in {unit}"),
      None => text,
    }
  }
}
