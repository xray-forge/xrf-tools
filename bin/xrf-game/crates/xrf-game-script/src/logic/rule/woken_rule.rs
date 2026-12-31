use crate::logic::rule::rule_id::RuleId;
use crate::logic::wake::logic_wake::LogicWake;

/// Rule woken by the tick, before its condition is evaluated.
pub(crate) struct WokenRule {
  pub(super) rule: RuleId,
  pub(super) wake: LogicWake,
}
