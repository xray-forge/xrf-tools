use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::game_action::GameAction;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;
use crate::logic::state_machine::declared::state_machine_form::StateMachineForm;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::written::state_machine_kind::StateMachineKind;

/// Starts a state machine in its initial state on the next tick, for its subject if it runs for one. A state
/// machine that runs already is left as it is, and a finished one starts again. A quest is refused: its own `starts`
/// start it.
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
    let definitions: &StateMachineDefinitions = api.context.logic.definitions.state_machines;

    if definitions
      .get(instance.state_machine)
      .is_some_and(|declared| declared.form == StateMachineForm::Quest)
    {
      return Err(GameActionError::from(StateMachineError::QuestStart {
        quest: String::from(self.state_machine.get_name()),
      }));
    }

    api.context.logic.state_machines.start(definitions, instance);

    Ok(())
  }
}
