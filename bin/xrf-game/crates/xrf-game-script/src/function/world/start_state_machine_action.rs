use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::game_action::GameAction;
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::written::state_machine_kind::StateMachineKind;

/// Starts a state machine in its initial state on the next tick, for its subject if it runs for one. A state
/// machine that runs already is left as it is, and a finished one starts again.
#[derive(Clone, Debug, Definition)]
pub struct StartStateMachineAction {
  /// State machine to start.
  pub state_machine: DefinitionReference<StateMachineKind>,
}

impl GameAction for StartStateMachineAction {
  const NAME: &'static str = "start_state_machine";

  type Subject = Option<ObjectId>;

  fn get_requirement(&self) -> Option<GameActionRequirement> {
    Some(GameActionRequirement::State(StateMachineEntry {
      state_machine: String::from(self.state_machine.get_name()),
      state: None,
    }))
  }

  fn run(&self, api: &mut GameObjectApi<'_>, subject: Option<ObjectId>) -> Result<(), GameActionError> {
    let instance: StateMachineInstanceId = api.require_state_machine(self.state_machine.get_name(), subject)?;

    api
      .context
      .logic
      .state_machines
      .start(api.context.logic.definitions.state_machines, instance);

    Ok(())
  }
}
