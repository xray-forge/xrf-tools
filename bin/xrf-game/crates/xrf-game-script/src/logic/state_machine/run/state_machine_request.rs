use xrf_game_archive::Archived;

use crate::logic::state_machine::declared::state_machine_id::StateMachineId;

/// State machine that enters a state on the next tick, whatever state it is in.
#[derive(Clone, Debug, Eq, PartialEq, Archived)]
pub(crate) struct StateMachineRequest {
  #[archived(required)]
  pub(crate) state_machine: StateMachineId,
  #[archived(required)]
  pub(crate) state: String,
}
