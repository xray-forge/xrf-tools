use xrf_game_expression::{ConditionTermReport, ExpressionRoles};

use crate::logic::trace::logic_cause::LogicCause;

/// Evaluation for an event of a rule or a transition whose condition did not hold.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FailedCondition {
  pub tick: u64,
  pub cause: LogicCause,
  /// Entities of the event that woke it.
  pub roles: ExpressionRoles,
  /// Every term of its condition as it was read then.
  pub terms: Vec<ConditionTermReport>,
}
