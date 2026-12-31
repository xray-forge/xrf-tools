use crate::event::declaration::event_definitions::EventDefinitions;
use crate::logic::logic_event::LogicEvent;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::world_state_machines::WorldStateMachines;

/// Parts of the game lent to scripts for its logic: rules, state machines and events.
pub struct ScriptLogicContext<'w> {
  pub rule_definitions: &'w RuleDefinitions,
  pub state_machine_definitions: &'w StateMachineDefinitions,
  pub state_machines: &'w mut WorldStateMachines,
  pub event_definitions: &'w EventDefinitions,
  /// Events emitted for the logic of the next tick.
  pub emitted_events: &'w mut Vec<LogicEvent>,
}
