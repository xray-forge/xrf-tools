use xrf_game_facts::FactId;

use crate::logic::rule::rule_event::RuleEvent;

/// What woke a rule.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuleCause {
  /// The game first had the rule.
  Start,
  /// This fact changed, the first of those it reads that did.
  Fact(FactId),
  Interval,
  Event(RuleEvent),
}
