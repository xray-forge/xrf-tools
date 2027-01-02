use std::sync::Arc;
use std::time::Duration;

use xrf_game_definition::{Definition, DefinitionNamedValues, DefinitionReference, DefinitionValue};
use xrf_game_expression::{
  ExpressionEntity, ExpressionField, ExpressionFieldEntry, ExpressionFieldValue, ExpressionFields, ExpressionScope,
  ExpressionType,
};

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
  /// when an entity that the event needs leaves the game meanwhile.
  #[field(default = 0.0, min = 0, unit = "seconds")]
  pub delay: f32,
  /// What it tells, by field: `scanner = subject, strength = 0.8` in a definition, `scanner=7` in a command. A field
  /// may be left out only when the event declares it with a `?`. An entity may be one that the event waited for tells;
  /// a number, a text and a yes or no are written out.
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

  /// Returns what `value` gives a field of the type `kind`: nothing for an entity that is nobody.
  ///
  /// # Errors
  ///
  /// Returns the reason the text is no value of the type.
  fn read_value(
    kind: ExpressionType,
    value: &DeclaredValue,
    api: &GameObjectApi<'_>,
  ) -> Result<Option<ExpressionFieldValue>, String> {
    Ok(match kind {
      ExpressionType::Entity => value
        .entity
        .as_ref()
        .and_then(|entity| api.find_entity(entity))
        .map(ExpressionFieldValue::Entity),
      ExpressionType::Number => Some(ExpressionFieldValue::Number(f32::parse(&value.text)?)),
      ExpressionType::Boolean => Some(ExpressionFieldValue::Boolean(bool::parse(&value.text)?)),
      _ => Some(ExpressionFieldValue::Text(value.text.as_str().into())),
    })
  }
}

impl GameAction for EmitEventAction {
  const NAME: &'static str = "emit_event";

  type Subject = ();

  fn find_problem(&self, scope: ExpressionScope<'_>) -> Option<String> {
    self.list_given(scope).find_map(|(field, value)| {
      let is_passed_on = |known: &ExpressionField| known.r#type != ExpressionType::Entity && *known.name == *value.text;
      let problem: String = match field.r#type {
        _ if scope.fields.iter().any(is_passed_on) => format!(
          "'{}' is what the event waited for tells, of which only entities are passed on: write the value out",
          value.text
        ),
        ExpressionType::Entity if value.text == DeclaredValue::NONE => {
          String::from("'none' is no entity: leave the field out")
        }
        ExpressionType::Entity => ExpressionEntity::read(&value.text, scope).err()?,
        ExpressionType::Number => f32::parse(&value.text).err()?,
        ExpressionType::Boolean => bool::parse(&value.text).err()?,
        _ => return None,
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

  fn list_undeclared_entities(&self, scope: ExpressionScope<'_>) -> Vec<ExpressionEntity> {
    self
      .list_given(scope)
      .filter(|(field, _)| field.r#type == ExpressionType::Entity)
      .filter_map(|(_, value)| value.entity.clone())
      .collect()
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
