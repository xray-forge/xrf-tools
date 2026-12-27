use xrf_game_definition::{Definition, DefinitionReference};

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_condition::GameCondition;
use crate::logic::state_machine::written::state_machine_definition::StateMachineKind;
use crate::logic::wake::world_read::WorldRead;

/// Whether a state machine is in a state. False for a state machine that has not started. A finished state machine
/// stays in its final state.
#[derive(Clone, Debug, Definition)]
pub struct InStateCondition {
  /// State machine it asks about.
  pub state_machine: DefinitionReference<StateMachineKind>,
  /// State of that state machine.
  pub state: String,
}

impl GameCondition for InStateCondition {
  const NAME: &'static str = "in_state";

  type Subject = ();

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Tracked(WorldRead::of_state_machine(self.state_machine.get_name()))
  }

  fn holds(&self, context: &GameQueryContext<'_>, (): ()) -> bool {
    context
      .state_machines
      .find_state(self.state_machine.get_name())
      .is_some_and(|row| row.state == self.state)
  }
}
