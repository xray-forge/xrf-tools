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
  /// Number of the quest, for one started with parameters.
  pub number: Option<u32>,
}

impl TransitionInstanceId {
  /// Creates the id of `transition`, one of the state machine of `instance`, as it runs there.
  pub fn new(transition: TransitionId, instance: StateMachineInstanceId) -> Self {
    Self {
      transition,
      subject: instance.subject,
      number: instance.number,
    }
  }

  /// Returns the instance it belongs to, of `state_machine`, whose transition it is.
  pub fn get_instance(self, state_machine: StateMachineId) -> StateMachineInstanceId {
    StateMachineInstanceId {
      state_machine,
      subject: self.subject,
      number: self.number,
    }
  }
}
