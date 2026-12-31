use xrf_game_definition::{Definition, DefinitionNamedValues, DefinitionReference};
use xrf_game_expression::{ExpressionEntity, ExpressionRoles, ExpressionScope};

use crate::api::game_object_api::GameObjectApi;
use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::declaration::event_id::EventId;
use crate::event::declaration::event_kind::EventKind;
use crate::event::event_error::EventError;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;
use crate::logic::logic_event::LogicEvent;

/// Emits an event for rules and state machines alone, which hear it on the next tick, 1024 events at most. Nothing else
/// changes: nobody dies of a death emitted. One that nothing waits for is refused.
#[derive(Clone, Debug, Definition)]
pub struct EmitEventAction {
  /// Event to emit.
  pub event: DefinitionReference<EventKind>,
  /// Entities that play its parts, by role: `roles.scanner = subject` in a definition, `scanner=7` in a command. A part
  /// left out, or given by a fact that holds nobody, is nobody's.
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

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    let events: &EventDefinitions = api.context.logic.event_definitions;
    let (event, declared): (EventId, &DeclaredEvent) = events.find_declared(self.event.get_name())?;

    declared.ensure_roles(self.roles.0.keys())?;

    if !api.context.logic.rule_definitions.waits_for(event)
      && !api.context.logic.state_machine_definitions.waits_for(event)
    {
      return Err(
        EventError::NoListener {
          event: declared.name.clone(),
        }
        .into(),
      );
    }

    if api.context.logic.emitted_events.len() >= LogicEvent::MAX_EMITTED {
      return Err(EventError::TooMany.into());
    }

    let roles: ExpressionRoles = declared.give_roles(|role| api.find_entity(self.roles.0.get(role)?));

    api.context.logic.emitted_events.push(LogicEvent { event, roles });

    Ok(())
  }
}
