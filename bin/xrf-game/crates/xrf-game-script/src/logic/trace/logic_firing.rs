use xrf_game_expression::{ConditionTermReport, ExpressionFields};

use crate::logic::trace::logic_action_outcome::LogicActionOutcome;
use crate::logic::trace::logic_cause::LogicCause;
use crate::logic::trace::logic_source::LogicSource;

/// One run of a rule's actions, one state that a state machine entered, or one objective of a quest that was done.
#[derive(Clone, Debug, PartialEq)]
pub struct LogicFiring {
  pub tick: u64,
  pub source: LogicSource,
  pub cause: LogicCause,
  /// What the event that woke it tells, with the subject of a state machine that runs for one.
  pub fields: ExpressionFields,
  /// Terms of its condition as it held; empty without one.
  pub terms: Vec<ConditionTermReport>,
  /// Actions it ran, in order.
  pub actions: Vec<LogicActionOutcome>,
}
