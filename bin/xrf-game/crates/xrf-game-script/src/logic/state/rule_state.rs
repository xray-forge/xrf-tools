use xrf_game_archive::Archived;

use crate::logic::rule::rule_id::RuleId;

/// What a game keeps of one rule.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub(crate) struct RuleState {
  #[archived(required)]
  pub(crate) rule: RuleId,
  /// Whether a rule that runs once has run.
  pub(crate) is_spent: bool,
}
