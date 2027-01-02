use xrf_game_objects::ObjectId;

use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_instance::StateMachineInstance;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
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

  /// Returns the state of the state machine `name` for `subject`, or `None` before it starts.
  pub(crate) fn find_state(&self, name: &str, subject: Option<ObjectId>) -> Option<&'a StateMachineInstance> {
    self.states.get(StateMachineInstanceId {
      state_machine: self.definitions.find(name)?,
      subject,
      number: None,
    })
  }

  /// Returns how many of the quest `name` run now.
  pub(crate) fn count_running(&self, name: &str) -> u32 {
    self
      .definitions
      .find(name)
      .map_or(0, |quest| self.states.count_running(quest))
  }
}
