use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::game_action::GameAction;
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::written::state_machine_kind::StateMachineKind;

/// Puts a state machine in a state on the next tick, whatever state it is in, for its subject if it runs for
/// one. The actions of entering the state run, and one that has not started starts. A quest that has ended stays so.
#[derive(Clone, Debug, Definition)]
pub struct EnterStateAction {
  /// State machine to move.
  pub state_machine: DefinitionReference<StateMachineKind>,
  /// State it enters; its initial one without one.
  pub state: Option<String>,
}

impl GameAction for EnterStateAction {
  const NAME: &'static str = "enter_state";

  type Subject = Option<ObjectId>;

  fn get_requirement(&self) -> Option<GameActionRequirement> {
    Some(GameActionRequirement::State(StateMachineEntry {
      state_machine: String::from(self.state_machine.get_name()),
      state: self.state.clone(),
    }))
  }

  fn run(&self, api: &mut GameObjectApi<'_>, subject: Option<ObjectId>) -> Result<(), GameActionError> {
    let instance: StateMachineInstanceId = api.require_state_machine(self.state_machine.get_name(), subject)?;

    api.context.logic.state_machines.request(
      api.context.logic.definitions.state_machines,
      instance,
      self.state.as_deref(),
    )?;

    Ok(())
  }
}
