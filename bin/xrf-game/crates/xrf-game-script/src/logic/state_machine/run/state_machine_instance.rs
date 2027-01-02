use xrf_collections::BTreeSet;
use xrf_game_serialization::StateSerialize;

use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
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
  /// Names of the objectives of a quest's state that are done since it was entered.
  pub done_objectives: BTreeSet<String>,
}

impl StateMachineInstance {
  /// Returns whether `transition` completes an objective that is done.
  pub fn has_done(&self, transition: &DeclaredTransition) -> bool {
    transition
      .objective
      .as_ref()
      .is_some_and(|objective| self.done_objectives.contains(objective))
  }

  /// Returns whether every objective of `state`, which it is in, is done.
  pub(crate) fn has_done_all(&self, state: &DeclaredState) -> bool {
    state
      .objectives
      .iter()
      .all(|objective| self.done_objectives.contains(&objective.name))
  }

  /// Returns when the state was entered.
  pub(crate) fn get_entered(&self) -> LogicMoment {
    LogicMoment {
      tick: self.entered,
      game_time: self.entered_game_time,
    }
  }
}
