use crate::logic::rule::rule_id::RuleId;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;

/// Piece of the world's logic that ran.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LogicSource {
  Rule(RuleId),
  /// State machine that entered a state.
  StateMachine {
    state_machine: StateMachineId,
    /// State it left, or `None` as it starts for the first time.
    from: Option<String>,
    to: String,
  },
}
