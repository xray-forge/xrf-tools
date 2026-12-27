use xrf_game_definition::{Definition, DefinitionReference};

use crate::api::game_object_api::GameObjectApi;
use crate::function::game_action::GameAction;
use crate::logic::state_machine::written::state_machine_definition::StateMachineKind;

/// Starts a state machine in its initial state on the next tick. A state machine that runs already is left as it is,
/// and a finished one starts again.
#[derive(Clone, Debug, Definition)]
pub struct StartStateMachineAction {
  /// State machine to start.
  pub state_machine: DefinitionReference<StateMachineKind>,
}

impl GameAction for StartStateMachineAction {
  const NAME: &'static str = "start_state_machine";

  type Subject = ();

  fn get_started(&self) -> Option<&str> {
    Some(self.state_machine.get_name())
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> bool {
    let definitions = api.context.state_machine_definitions;

    api
      .context
      .state_machines
      .start(definitions, self.state_machine.get_name())
  }
}
