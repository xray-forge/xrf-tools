use crate::thread::loop_pause_reason::LoopPauseReason;

/// The named holds standing on the loop, in the order they were taken, each at most once: the loop ticks only while
/// none stands, or while a step runs under them. A set rather than a count, so a hold let go twice lets go nothing
/// more, and the pace can say who holds.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct LoopHolds {
  /// The holds standing, in the order taken.
  reasons: Vec<LoopPauseReason>,
}

impl LoopHolds {
  /// Holds the loop for `reason`, answering whether it was not held for it already.
  pub(crate) fn hold(&mut self, reason: LoopPauseReason) -> bool {
    if self.reasons.contains(&reason) {
      return false;
    }

    self.reasons.push(reason);

    true
  }

  /// Lets go the hold for `reason`, answering whether one stood.
  pub(crate) fn release(&mut self, reason: LoopPauseReason) -> bool {
    let count: usize = self.reasons.len();

    self.reasons.retain(|held| *held != reason);

    self.reasons.len() != count
  }

  /// Whether no hold stands.
  pub(crate) fn is_empty(&self) -> bool {
    self.reasons.is_empty()
  }

  /// The holds standing, in the order taken.
  pub(crate) fn list(&self) -> Vec<LoopPauseReason> {
    self.reasons.clone()
  }
}
