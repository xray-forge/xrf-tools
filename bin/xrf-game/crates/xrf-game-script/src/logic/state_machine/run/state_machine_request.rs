use xrf_game_serialization::StateSerialize;

use crate::logic::state_machine::declared::state_machine_id::StateMachineId;

/// State machine that enters a state on the next tick, whatever state it is in.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub(crate) struct StateMachineRequest {
  #[state(required)]
  pub(crate) state_machine: StateMachineId,
  #[state(required)]
  pub(crate) state: String,
}
