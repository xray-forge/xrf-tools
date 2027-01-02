use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::emitted_event::EmittedEvent;
use crate::logic::logic_definitions::LogicDefinitions;
use crate::logic::state_machine::run::world_state_machines::WorldStateMachines;

/// Parts of the game lent to scripts for its logic: rules, state machines and events.
pub struct ScriptLogicContext<'w> {
  pub definitions: LogicDefinitions<'w>,
  pub state_machines: &'w mut WorldStateMachines,
  pub event_definitions: &'w EventDefinitions,
  /// Events emitted, which wait to be told.
  pub emitted_events: &'w mut Vec<EmittedEvent>,
}
