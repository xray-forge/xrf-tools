use xrf_game_expression::ExpressionRoles;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::logic::state_machine::declared::state_machine_id::StateMachineId;

/// State machine as it runs for one subject, or for none.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, StateSerialize)]
pub struct StateMachineInstanceId {
  #[state(required)]
  pub state_machine: StateMachineId,
  /// Entity it runs for; `None` for a state machine that runs for none.
  pub subject: Option<ObjectId>,
}

impl StateMachineInstanceId {
  /// Returns the entities its conditions and actions may name whatever woke them.
  pub fn to_roles(self) -> ExpressionRoles {
    let roles: ExpressionRoles = ExpressionRoles::default();

    match self.subject {
      Some(subject) => roles.with_subject(subject),
      None => roles,
    }
  }
}
