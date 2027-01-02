use xrf_game_serialization::StateSerialize;

use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::wake::logic_moment::LogicMoment;

/// State of one state machine that has started, for its subject if it runs for one.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub struct StateMachineInstance {
  #[state(required)]
  pub id: StateMachineInstanceId,
  /// Name of the state, kept by name so that a save outlives a change of the state machine's other states.
  #[state(required)]
  pub state: String,
  /// Tick the state was entered at.
  pub entered: u64,
  /// Game milliseconds since the start of the game at which it was entered.
  pub entered_game_time: u64,
}

impl StateMachineInstance {
  /// Returns when the state was entered.
  pub(crate) fn get_entered(&self) -> LogicMoment {
    LogicMoment {
      tick: self.entered,
      game_time: self.entered_game_time,
    }
  }
}
