use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::ObjectId;

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_condition::GameCondition;
use crate::logic::state_machine::written::state_machine_kind::StateMachineKind;
use crate::logic::wake::world_read::WorldRead;

/// Whether a state machine or a quest is in a state. One that runs for a subject is asked with that object first:
/// `in_state(fact.guide, door, open)`. False for a state machine that has not started. A finished state machine stays
/// in its final state.
#[derive(Clone, Debug, Definition)]
pub struct InStateCondition {
  /// State machine or quest it asks about.
  pub state_machine: DefinitionReference<StateMachineKind>,
  /// State of that state machine.
  pub state: String,
}

impl GameCondition for InStateCondition {
  const NAME: &'static str = "in_state";

  type Subject = Option<ObjectId>;

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Tracked(WorldRead::of_state_machine(self.state_machine.get_name()))
  }

  fn holds(&self, context: &GameQueryContext<'_>, subject: Option<ObjectId>) -> bool {
    context
      .state_machines
      .find_state(self.state_machine.get_name(), subject)
      .is_some_and(|row| row.state == self.state)
  }
}
