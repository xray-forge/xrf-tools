use xrf_game_expression::ExpressionFields;

use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::run::transition_instance_id::TransitionInstanceId;
use crate::logic::wake::world_read::WorldRead;

/// Quest as its definition reads with the values it was started with.
#[derive(Debug)]
pub(crate) struct StartedQuest {
  pub(crate) values: ExpressionFields,
  /// It has the states and the transitions of its definition, in the same order.
  pub(crate) declared: DeclaredStateMachine,
  /// What wakes its transitions for its values.
  pub(crate) reads: Vec<(WorldRead, TransitionInstanceId)>,
}
