use xrf_collections::VecDeque;

use crate::logic::rule::rule_id::RuleId;
use crate::logic::trace::rule_firing::RuleFiring;

/// Latest firings of a game's rules, for tools alone: it is neither saved nor digested, and nothing in play reads it.
#[derive(Clone, Debug, Default)]
pub struct RuleTrace {
  /// Oldest first, at most [`Self::CAPACITY`].
  firings: VecDeque<RuleFiring>,
}

impl RuleTrace {
  pub const CAPACITY: usize = 256;

  /// Returns the firings kept, latest first.
  pub fn iter(&self) -> impl Iterator<Item = &RuleFiring> {
    self.firings.iter().rev()
  }

  /// Returns the latest firing of `rule`, if it is still kept.
  pub fn find_last(&self, rule: RuleId) -> Option<&RuleFiring> {
    self.iter().find(|firing| firing.rule == rule)
  }

  /// Adds `firing`, dropping the oldest when full.
  pub(crate) fn push(&mut self, firing: RuleFiring) {
    if self.firings.len() == Self::CAPACITY {
      self.firings.pop_front();
    }

    self.firings.push_back(firing);
  }
}
