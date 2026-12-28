use xrf_game_definition::{Definition, DefinitionNamedValues, DefinitionReference};
use xrf_game_expression::{ExpressionEntity, ExpressionRoles, ExpressionScope};

use crate::api::game_object_api::GameObjectApi;
use crate::event::declaration::event_definition::EventKind;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::declaration::event_id::EventId;
use crate::function::game_action::GameAction;
use crate::logic::logic_event::LogicEvent;

/// Emits an event that a definition declares. Rules and state machines hear it on the next tick, 1024 events at most.
#[derive(Clone, Debug, Definition)]
pub struct EmitEventAction {
  /// Event to emit.
  pub event: DefinitionReference<EventKind>,
  /// Entities that play its parts: `roles.scanner = subject`. A part left out is nobody's.
  pub roles: DefinitionNamedValues<ExpressionEntity>,
}

impl GameAction for EmitEventAction {
  const NAME: &'static str = "emit_event";

  type Subject = ();

  fn list_entities(&self, _: ExpressionScope<'_>) -> Vec<ExpressionEntity> {
    self.roles.0.values().cloned().collect()
  }

  fn get_emitted(&self) -> Option<&EmitEventAction> {
    Some(self)
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> bool {
    if api.context.emitted_events.len() >= LogicEvent::MAX_EMITTED {
      return false;
    }

    let events: &EventDefinitions = api.context.event_definitions;
    let Some(event): Option<EventId> = events.find(self.event.get_name()) else {
      return false;
    };
    let roles: ExpressionRoles = events
      .get(event)
      .map(|declared| declared.give_roles(|role| api.find_entity(self.roles.0.get(role)?)))
      .unwrap_or_default();

    api.context.emitted_events.push(LogicEvent { event, roles });

    true
  }
}
