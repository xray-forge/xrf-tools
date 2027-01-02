use xrf_game_serialization::StateSerialize;

use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;

/// State machine that enters a state on the next tick, whatever state it is in.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub(crate) struct StateMachineRequest {
  #[state(required)]
  pub(crate) id: StateMachineInstanceId,
  #[state(required)]
  pub(crate) state: String,
  /// Name of the one of a quest's `starts` that leads to the state, whose actions and rewards are its own. `None` for a
  /// state entered from outside.
  pub(crate) start: Option<String>,
}
