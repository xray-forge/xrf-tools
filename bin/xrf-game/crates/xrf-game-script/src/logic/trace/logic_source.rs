use crate::logic::rule::rule_id::RuleId;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;

/// Piece of the world's logic that ran.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LogicSource {
  Rule(RuleId),
  /// State machine that entered a state, with its subject if it runs for one.
  StateMachine {
    id: StateMachineInstanceId,
    /// State it left, or `None` as it starts for the first time.
    from: Option<String>,
    to: String,
  },
}
