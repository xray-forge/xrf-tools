use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_instance::StateMachineInstance;
use crate::logic::state_machine::run::world_state_machines::WorldStateMachines;

/// States of a game's state machines by their names, as conditions read them.
#[derive(Clone, Copy)]
pub struct StateMachineValues<'a> {
  definitions: &'a StateMachineDefinitions,
  states: &'a WorldStateMachines,
}

impl<'a> StateMachineValues<'a> {
  /// Reads `states`, those of the state machines of `definitions`.
  pub fn new(definitions: &'a StateMachineDefinitions, states: &'a WorldStateMachines) -> Self {
    Self { definitions, states }
  }

  /// Returns the state of the state machine `name`, or `None` before it starts.
  pub(crate) fn find_state(&self, name: &str) -> Option<&'a StateMachineInstance> {
    self.states.get(self.definitions.find(name)?)
  }
}
