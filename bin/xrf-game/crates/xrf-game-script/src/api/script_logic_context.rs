use crate::event::declaration::event_definitions::EventDefinitions;
use crate::logic::logic_definitions::LogicDefinitions;
use crate::logic::logic_event::LogicEvent;
use crate::logic::state_machine::run::world_state_machines::WorldStateMachines;

/// Parts of the game lent to scripts for its logic: rules, state machines and events.
pub struct ScriptLogicContext<'w> {
  pub definitions: LogicDefinitions<'w>,
  pub state_machines: &'w mut WorldStateMachines,
  pub event_definitions: &'w EventDefinitions,
  /// Events emitted for the logic of the next tick.
  pub emitted_events: &'w mut Vec<LogicEvent>,
}
