use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::game_action::GameAction;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::written::state_machine_definition::StateMachineKind;

/// Starts a state machine in its initial state on the next tick, for the `entity` if it runs for a subject. A state
/// machine that runs already is left as it is, and a finished one starts again.
#[derive(Clone, Debug, Definition)]
pub struct StartStateMachineAction {
  /// State machine to start.
  pub state_machine: DefinitionReference<StateMachineKind>,
}

impl GameAction for StartStateMachineAction {
  const NAME: &'static str = "start_state_machine";

  type Subject = Option<ObjectId>;

  fn get_started(&self) -> Option<&str> {
    Some(self.state_machine.get_name())
  }

  fn run(&self, api: &mut GameObjectApi<'_>, subject: Option<ObjectId>) -> bool {
    // A fact may name an object that is gone.
    if subject.is_some_and(|subject| !api.context.objects.get_records().contains(subject)) {
      return false;
    }

    let definitions: &StateMachineDefinitions = api.context.state_machine_definitions;

    definitions
      .find_instance(self.state_machine.get_name(), subject)
      .is_ok_and(|instance| api.context.state_machines.start(definitions, instance))
  }
}
