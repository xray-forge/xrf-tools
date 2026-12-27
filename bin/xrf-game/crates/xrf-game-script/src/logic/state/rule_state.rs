use xrf_game_archive::Archived;

use crate::logic::rule::rule_id::RuleId;

/// What a game keeps of one rule.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub(crate) struct RuleState {
  #[archived(required)]
  pub(crate) rule: RuleId,
  /// Whether a rule that runs once has run.
  pub(crate) is_spent: bool,
  /// Whether the condition that a rule waits for held when last evaluated, so the rule runs only as it becomes true.
  pub(crate) is_holding: bool,
}
