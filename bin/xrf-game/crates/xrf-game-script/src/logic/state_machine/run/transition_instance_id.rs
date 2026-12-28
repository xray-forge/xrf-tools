use xrf_game_objects::ObjectId;

use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::declared::transition_id::TransitionId;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;

/// Transition of a state machine as it runs for one subject, or for none.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TransitionInstanceId {
  /// First, as transitions are evaluated in its order.
  pub transition: TransitionId,
  pub subject: Option<ObjectId>,
}

impl TransitionInstanceId {
  /// Returns the instance it belongs to, of `state_machine`, whose transition it is.
  pub(crate) fn get_instance(self, state_machine: StateMachineId) -> StateMachineInstanceId {
    StateMachineInstanceId {
      state_machine,
      subject: self.subject,
    }
  }
}
