use xrf_game_expression::ConditionTermReport;
use xrf_game_objects::ObjectId;

use crate::logic::rule::rule_id::RuleId;
use crate::logic::trace::rule_cause::RuleCause;

/// One run of a rule's actions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleFiring {
  pub tick: u64,
  pub rule: RuleId,
  pub cause: RuleCause,
  pub subject: Option<ObjectId>,
  /// Terms of its condition as it held; empty without one.
  pub terms: Vec<ConditionTermReport>,
  /// Whether each action's change was made, in order.
  pub taken: Vec<bool>,
}
