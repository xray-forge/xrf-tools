use xrf_game_archive::Archived;

use crate::logic::state_machine::declared::state_machine_id::StateMachineId;

/// State of one state machine that has started.
#[derive(Clone, Debug, Eq, PartialEq, Archived)]
pub struct StateMachineInstance {
  #[archived(required)]
  pub state_machine: StateMachineId,
  /// Name of the state, kept by name so that a save outlives a change of the state machine's other states.
  #[archived(required)]
  pub state: String,
  /// Tick the state was entered at.
  pub entered: u64,
}
