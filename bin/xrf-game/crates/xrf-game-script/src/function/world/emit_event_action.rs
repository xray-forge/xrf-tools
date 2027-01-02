use std::sync::Arc;
use std::time::Duration;

use xrf_game_definition::{Definition, DefinitionNamedValues, DefinitionReference, DefinitionValue};
use xrf_game_expression::{
  ExpressionField, ExpressionFieldEntry, ExpressionFieldValue, ExpressionFields, ExpressionRead, ExpressionScope,
  ExpressionType,
};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_kind::EventKind;
use crate::event::event_error::EventError;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::game_action::GameAction;
use crate::function::world::declared_value::DeclaredValue;

/// Emits an event, which rules, state machines and script handlers hear on the next tick, or after a `delay`. At most
/// 1024 wait at once. Nothing else changes: nobody dies of a death emitted. One that nothing waits for is refused.
#[derive(Clone, Debug, Definition)]
pub struct EmitEventAction {
  /// Event to emit.
  pub event: DefinitionReference<EventKind>,
  /// Real seconds of play until it is heard. It waits through a save, `cancel_event` takes it back, and it is dropped
  /// when an object that the event needs leaves the game meanwhile.
  #[field(default = 0.0, min = 0, unit = "seconds")]
  pub delay: f32,
  /// What it tells, by field: `scanner = event.subject, strength = 0.8, note = "near the gate"` in a definition,
  /// `scanner=7` in a command. A field may be left out only when the event declares it with a `?`. A value may be read
  /// from a fact or from the event that the action waited for, and a text stands in quotes.
  pub fields: DefinitionNamedValues<DeclaredValue>,
}

impl EmitEventAction {
  /// Returns the fields it gives that the event declares in `scope`, each with its value.
  fn list_given<'s>(
    &'s self,
    scope: ExpressionScope<'s>,
  ) -> impl Iterator<Item = (&'s ExpressionField, &'s DeclaredValue)> {
    scope
      .events
      .and_then(|events| events.find_fields(self.event.get_name()))
      .unwrap_or_default()
      .iter()
      .filter_map(|field| Some((field, self.fields.0.get(&*field.name)?)))
  }

  /// Returns what `value` gives a field of the type `kind`: nothing for a value that is read and is none now.
  ///
  /// # Errors
  ///
  /// Returns the reason the text is no value of the type.
  fn read_value(
    kind: ExpressionType,
    value: &DeclaredValue,
    api: &GameObjectApi<'_>,
  ) -> Result<Option<ExpressionFieldValue>, String> {
    if kind == ExpressionType::Object {
      let object: Option<ObjectId> = value.object.as_ref().and_then(|object| api.find_object(object));

      return Ok(object.map(ExpressionFieldValue::Object));
    }

    let text: Option<String> = match &value.read {
      Some(read) => api.find_text(read),
      None => Some(value.text.clone()),
    };

    text
      .map(|text| {
        Ok(match kind {
          ExpressionType::Number => ExpressionFieldValue::Number(f32::parse(&text)?),
          ExpressionType::Boolean => ExpressionFieldValue::Boolean(bool::parse(&text)?),
          _ => ExpressionFieldValue::Text(text.into()),
        })
      })
      .transpose()
  }
}

impl GameAction for EmitEventAction {
  const NAME: &'static str = "emit_event";

  type Subject = ();

  fn find_problem(&self, scope: ExpressionScope<'_>) -> Option<String> {
    self.list_given(scope).find_map(|(field, value)| {
      let problem: String = if field.r#type == ExpressionType::Object && value.text == DeclaredValue::NONE {
        String::from("'none' is no object: leave the field out")
      } else {
        value.find_problem(field.r#type, scope)?
      };

      Some(format!(
        "cannot give '{}' of the event '{}': {problem}",
        field.name,
        self.event.get_name()
      ))
    })
  }

  fn get_requirement(&self) -> Option<GameActionRequirement> {
    Some(GameActionRequirement::Event(self.clone()))
  }

  fn list_undeclared_reads(&self) -> Vec<ExpressionRead> {
    self.fields.0.values().filter_map(|value| value.read.clone()).collect()
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    let event: &str = self.event.get_name();
    let (_, declared): (_, &DeclaredEvent) = api.context.logic.event_definitions.find_declared(event)?;

    declared.ensure_given(self.fields.0.keys().map(String::as_str))?;

    let mut fields: Vec<ExpressionFieldEntry> = Vec::with_capacity(self.fields.0.len());

    for field in &declared.fields {
      let Some(value) = self.fields.0.get(&*field.name) else {
        continue;
      };
      let value: Option<ExpressionFieldValue> =
        Self::read_value(field.r#type, value, api).map_err(|problem| EventError::FieldValue {
          event: String::from(event),
          field: field.name.to_string(),
          problem,
        })?;

      fields.extend(value.map(|value| ExpressionFieldEntry {
        field: Arc::clone(&field.name),
        value,
      }));
    }

    // More seconds than can be counted are never over.
    let delay: Duration = Duration::try_from_secs_f32(self.delay).unwrap_or(Duration::MAX);

    Ok(api.emit_event(event, &ExpressionFields::from_iter(fields), delay)?)
  }
}
