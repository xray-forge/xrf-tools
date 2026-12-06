use crate::thread::loop_pause_reason::LoopPauseReason;

/// Named loop holds in the order taken, each at most once; the loop ticks only with none or while a step runs. A set
/// rather than a count, so double releases do nothing and the pace can name holders.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct LoopHolds {
  /// Current holds in order.
  reasons: Vec<LoopPauseReason>,
}

impl LoopHolds {
  /// Adds a hold for `reason`, returning whether it was new.
  pub(crate) fn hold(&mut self, reason: LoopPauseReason) -> bool {
    if self.reasons.contains(&reason) {
      return false;
    }

    self.reasons.push(reason);

    true
  }

  /// Releases the hold for `reason`, returning whether it existed.
  pub(crate) fn release(&mut self, reason: LoopPauseReason) -> bool {
    let count: usize = self.reasons.len();

    self.reasons.retain(|held| *held != reason);

    self.reasons.len() != count
  }

  /// Returns whether there are no holds.
  pub(crate) fn is_empty(&self) -> bool {
    self.reasons.is_empty()
  }

  /// Lists the holds in order.
  pub(crate) fn list(&self) -> Vec<LoopPauseReason> {
    self.reasons.clone()
  }
}
