use xrf_game_expression::ExpressionFields;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::logic::state_machine::declared::state_machine_id::StateMachineId;

/// State machine as it runs for one subject, or for none.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, StateSerialize)]
pub struct StateMachineInstanceId {
  #[state(required)]
  pub state_machine: StateMachineId,
  /// Object it runs for; `None` for a state machine that runs for none.
  pub subject: Option<ObjectId>,
}

impl StateMachineInstanceId {
  /// Returns what its conditions and actions may read whatever woke them.
  pub fn to_fields(self) -> ExpressionFields {
    let fields: ExpressionFields = ExpressionFields::default();

    match self.subject {
      Some(subject) => fields.with_subject(subject),
      None => fields,
    }
  }
}
