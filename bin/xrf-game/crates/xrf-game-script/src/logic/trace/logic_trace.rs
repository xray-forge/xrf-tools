use xrf_collections::VecDeque;

use crate::logic::rule::rule_id::RuleId;
use crate::logic::trace::logic_firing::LogicFiring;
use crate::logic::trace::logic_source::LogicSource;

/// Latest runs of a game's rules and state machines, for tools alone: it is neither saved nor digested, and nothing in
/// play reads it.
#[derive(Clone, Debug, Default)]
pub struct LogicTrace {
  /// Oldest first, at most [`Self::CAPACITY`].
  firings: VecDeque<LogicFiring>,
}

impl LogicTrace {
  pub const CAPACITY: usize = 256;

  /// Returns the firings kept, latest first.
  pub fn iter(&self) -> impl Iterator<Item = &LogicFiring> {
    self.firings.iter().rev()
  }

  /// Returns the latest firing of `rule`, if it is still kept.
  pub fn find_last(&self, rule: RuleId) -> Option<&LogicFiring> {
    self.iter().find(|firing| firing.source == LogicSource::Rule(rule))
  }

  /// Adds `firing`, dropping the oldest when full.
  pub(crate) fn push(&mut self, firing: LogicFiring) {
    if self.firings.len() == Self::CAPACITY {
      self.firings.pop_front();
    }

    self.firings.push_back(firing);
  }
}
