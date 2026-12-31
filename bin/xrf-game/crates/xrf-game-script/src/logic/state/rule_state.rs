use xrf_game_serialization::StateSerialize;

use crate::logic::rule::rule_id::RuleId;

/// State that a game keeps of one rule.
#[derive(Clone, Copy, Debug, Eq, PartialEq, StateSerialize)]
pub(crate) struct RuleState {
  #[state(required)]
  pub(crate) rule: RuleId,
  /// Whether the rule has run. Kept of every rule, so one that is made to run once after it ran does not run again.
  pub(crate) has_run: bool,
  /// Whether the condition that a rule waits for held when last evaluated, so the rule runs only as it becomes true.
  pub(crate) is_holding: bool,
}
