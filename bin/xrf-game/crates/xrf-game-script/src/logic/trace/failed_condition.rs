use xrf_game_expression::{ConditionTermReport, ExpressionFields};

use crate::logic::trace::logic_cause::LogicCause;

/// Evaluation for an event of a rule or a transition whose condition did not hold.
#[derive(Clone, Debug, PartialEq)]
pub struct FailedCondition {
  pub tick: u64,
  pub cause: LogicCause,
  /// What the event that woke it tells.
  pub fields: ExpressionFields,
  /// Every term of its condition as it was read then.
  pub terms: Vec<ConditionTermReport>,
}
